//! Scenic persistence for the editor projection. The application owns geometry encoding.
use super::*;
use scenic::{Prim, Property, Value, Result, Error};

pub trait ScenicData: Sized {
    fn read_data(prim: &Prim) -> Result<Self>;
    fn write_data(&self, prim: &mut Prim) -> Result<()>;
}
fn error(s: &str) -> Error { Error(s.into()) }
fn set(p: &mut Prim, name: &str, ty: &str, value: Value) {
    p.properties.insert(name.into(), Property { type_name: ty.into(), value });
}
fn get<'a>(p: &'a Prim, name: &str) -> Option<&'a Value> { p.properties.get(name).map(|p| &p.value) }
fn name(p: &Prim) -> String { match get(p,"displayName") { Some(Value::String(s)) => s.clone(), _ => p.name.clone() } }
fn number(v: &Value) -> Option<u32> { match v { Value::Atom(s) => s.parse().ok(), _ => None } }
fn atom(v: impl ToString) -> Value { Value::Atom(v.to_string()) }
fn flag(p: &Prim, key: &str, default: bool) -> bool { match get(p,key) { Some(Value::Atom(s)) => s.parse().unwrap_or(default), _ => default } }
fn pair(p: &Prim, key: &str) -> Option<[u32;2]> { match get(p,key)? { Value::Tuple(v)|Value::Array(v) if v.len()==2 => Some([number(&v[0])?,number(&v[1])?]), _ => None } }
fn json<T: serde::de::DeserializeOwned>(p: &Prim, key: &str) -> Result<Option<T>> { match get(p,key) { None => Ok(None), Some(Value::String(s)) => serde_json::from_str(s).map(Some).map_err(|e| Error(e.to_string())), _ => Err(error("invalid editor property")) } }
fn put_json<T: Serialize>(p: &mut Prim, key: &str, value: &T) -> Result<()> { set(p,key,"string",Value::String(serde_json::to_string(value).map_err(|e| Error(e.to_string()))?)); Ok(()) }
fn fresh(kind: &str, name: &str) -> Prim { Prim { specifier:"def".into(),kind:kind.into(),name:name.into(),..Prim::default() } }
fn unique(children: &[Prim], prefix: &str) -> String { (1..).map(|i|format!("{prefix}{i}")).find(|n| !children.iter().any(|p| &p.name==n)).unwrap() }
fn named(p: &mut Prim, display: &str) { set(p,"displayName","string",Value::String(display.into())); }
fn read_key<D: ScenicData>(p: &Prim) -> Result<Key<D>> { Ok(Key { data:D::read_data(p)?,tween:flag(p,"uiTween",false),motion:json::<Option<motion::MotionCurve>>(p,"uiMotion")?.flatten(),motion_channels:json(p,"uiMotionChannels")?.unwrap_or_default() }) }
fn write_key<D: ScenicData>(k: &Key<D>, p: &mut Prim) -> Result<()> { k.data.write_data(p)?; set(p,"uiTween","bool",atom(k.tween)); if let Some(curve)=k.motion {put_json(p,"uiMotion",&curve)?;}else{p.properties.remove("uiMotion");} put_json(p,"uiMotionChannels",&k.motion_channels) }
impl<D: ScenicData> Document<D> {
    pub fn from_scenic(source: scenic::Document) -> Result<Self> {
        source.validate_names()?;
        let root = source.roots.iter().find(|p|p.kind=="Document" && p.specifier=="def").ok_or_else(||error("missing Document"))?;
        let mut scenes=Vec::new();
        for s in root.children.iter().filter(|p|p.kind=="Scene" && p.specifier=="def") {
            let mut layers=Vec::new();
            for l in s.children.iter().filter(|p|p.kind=="Layer" && p.specifier=="def") {
                let mut keys=BTreeMap::from([(1,read_key(l)?)]);
                for k in l.children.iter().filter(|p|p.kind=="UiKey") { let f=get(k,"frame").and_then(number).filter(|f|*f>1).ok_or_else(||error("invalid key frame"))?; if keys.insert(f,read_key(k)?).is_some(){return Err(error("duplicate key frame"));} }
                layers.push(Layer { name:name(l),visible:flag(l,"visible",true),locked:flag(l,"locked",false),header_color:match get(l,"uiLayerColor"){Some(Value::Tuple(v)) if v.len()==3 => (||Some([u8::try_from(number(&v[0])?).ok()?,u8::try_from(number(&v[1])?).ok()?,u8::try_from(number(&v[2])?).ok()?]))(),_=>None},keys,animation:json(l,"uiAnimation")?.unwrap_or_default(),scenic_source:Some(l.clone()) });
            }
            let timing=pair(s,"timing").unwrap_or([1,120]);
            if timing[0]!=1 || timing[1]==0 {return Err(error("editor requires timing starting at frame 1"));}
            scenes.push(Scene { name:name(s),frames:timing[1],layers,scenic_source:Some(s.clone()) });
        }
        let first=root.children.iter().find(|p|p.kind=="Scene");
        let size=pair(root,"size").or_else(||first.and_then(|s|pair(s,"size"))).unwrap_or([1920,1080]);
        let fps=get(root,"fps").or_else(||first.and_then(|s|get(s,"fps"))).and_then(|v| match v {Value::Atom(s)=>s.parse::<f64>().ok().filter(|f|f.is_finite()&&*f>=1.&&*f<=u32::MAX as f64&&f.fract()==0.).map(|f|f as u32),_=>None});
        for s in root.children.iter().filter(|p|p.kind=="Scene" && p.specifier=="def") {
            if get(s,"size").is_some() && pair(s,"size")!=Some(size) {return Err(error("different scene sizes are not supported by this editor"));}
            if let Some(v)=get(s,"fps") { let rate=match v {Value::Atom(a)=>a.parse::<f64>().ok(),_=>None}; if rate!=fps.map(f64::from) || rate.is_none(){return Err(error("different or fractional scene FPS is not supported by this editor"));} }
        }
        if get(root,"fps").is_some() && fps.is_none(){return Err(error("invalid or fractional document FPS"));}
        validate_editor_names(&scenes)?;
        Ok(Self {title:name(root),size,fps,scenes,scenic_source:Some(source)})
    }
    pub fn parse_scenic(text: &str) -> Result<Self> { Self::from_scenic(scenic::parse(text)?) }
    pub fn to_scenic(&self) -> Result<scenic::Document> {
        validate_editor_names(&self.scenes)?;
        let mut out=self.scenic_source.clone().unwrap_or_default();
        let index=out.roots.iter().position(|p|p.kind=="Document"&&p.specifier=="def");
        let mut root=index.map(|i|out.roots[i].clone()).unwrap_or_else(||fresh("Document","Document"));
        named(&mut root,&self.title); set(&mut root,"size","int2",Value::Tuple(self.size.iter().map(|v|atom(*v)).collect()));
        if let Some(f)=self.fps {set(&mut root,"fps","float",atom(f));} else {root.properties.remove("fps");}
        root.children.retain(|p|p.kind!="Scene"||p.specifier!="def");
        let reserved:Vec<_>=self.scenes.iter().filter_map(|s|s.scenic_source.clone()).collect();
        for s in &self.scenes {
            let mut p=s.scenic_source.clone().unwrap_or_else(||fresh("Scene",&unique(&[root.children.clone(),reserved.clone()].concat(),"Scene")));
            named(&mut p,&s.name);set(&mut p,"timing","int2",Value::Tuple(vec![atom(1),atom(s.frames)]));
            set(&mut p,"size","int2",Value::Tuple(self.size.iter().map(|v|atom(*v)).collect()));
            if let Some(f)=self.fps {set(&mut p,"fps","float",atom(f));}else{p.properties.remove("fps");}
            p.children.retain(|n|n.kind!="Layer"||n.specifier!="def");
            let reserved:Vec<_>=s.layers.iter().filter_map(|l|l.scenic_source.clone()).collect();
            for l in &s.layers {
                let mut q=l.scenic_source.clone().unwrap_or_else(||fresh("Layer",&unique(&[p.children.clone(),reserved.clone()].concat(),"Layer")));
                named(&mut q,&l.name);set(&mut q,"visible","bool",atom(l.visible));set(&mut q,"locked","bool",atom(l.locked));put_json(&mut q,"uiAnimation",&l.animation)?;
                if let Some(c)=l.header_color{set(&mut q,"uiLayerColor","int3",Value::Tuple(c.into_iter().map(atom).collect()));}else{q.properties.remove("uiLayerColor");}
                let old=q.children.clone();q.children.retain(|n|n.kind!="UiKey");
                write_key(l.keys.get(&1).ok_or_else(||error("missing first key"))?,&mut q)?;
                for (&f,k) in l.keys.range(2..) {let mut n=old.iter().find(|n|n.kind=="UiKey"&&get(n,"frame").and_then(number)==Some(f)).cloned().unwrap_or_else(||fresh("UiKey",&unique(&q.children,"Key")));set(&mut n,"frame","uint",atom(f));write_key(k,&mut n)?;q.children.push(n);}
                p.children.push(q);
            }
            root.children.push(p);
        }
        if let Some(i)=index {out.roots[i]=root;}else{out.roots.push(root);} out.validate_names()?; Ok(out)
    }
    pub fn write_scenic(&self) -> Result<String> { Ok(scenic::write(&self.to_scenic()?)) }
    /// Refresh the retained source after saving, so newly allocated paths stay stable.
    pub fn commit_scenic(&mut self) -> Result<String> { let source=self.to_scenic()?;let text=scenic::write(&source);*self=Self::from_scenic(source)?;Ok(text) }
}

fn validate_editor_names<D>(scenes:&[Scene<D>])->Result<()> {
    let mut names=std::collections::HashSet::new();
    for s in scenes {
        if !scenic::is_identifier(&s.name)||!names.insert(&s.name){return Err(error("Invalid or duplicate scene name"));}
        let mut layers=std::collections::HashSet::new();
        for l in &s.layers {if !scenic::is_identifier(&l.name)||!layers.insert(&l.name){return Err(error("Invalid or duplicate layer name"));}}
    }
    Ok(())
}

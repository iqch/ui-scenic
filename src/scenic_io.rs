//! Scenic persistence for the editor projection. The application owns geometry encoding.
use super::*;
use scenic::{Prim, Property, Value, Result, Error};

pub trait ScenicData: Sized {
    fn attribute_channels(owner:&Prim,relative:&str,name:&str)->Vec<String>{
        attribute_paths(owner,relative,name)
    }
    fn prepare_attributes(_layer:&mut Prim,_animation:&Animation)->Result<()>{Ok(())}
    fn read_data(prim: &Prim) -> Result<Self>;
    fn write_data(&self, prim: &mut Prim) -> Result<()>;
}
fn error(s: &str) -> Error { Error(s.into()) }
fn set(p: &mut Prim, name: &str, ty: &str, value: Value) {
    p.properties.insert(name.into(), Property { type_name: ty.into(), value });
}
fn get<'a>(p: &'a Prim, name: &str) -> Option<&'a Value> { p.properties.get(name).map(|p| &p.value) }
fn name(p: &Prim) -> String { p.name.clone() }
fn number(v: &Value) -> Option<u32> { match v { Value::Atom(s) => s.parse().ok(), _ => None } }
fn atom(v: impl ToString) -> Value { Value::Atom(v.to_string()) }
fn flag(p: &Prim, key: &str, default: bool) -> bool { match get(p,key) { Some(Value::Atom(s)) => s.parse().unwrap_or(default), _ => default } }
fn pair(p: &Prim, key: &str) -> Option<[u32;2]> { match get(p,key)? { Value::Tuple(v)|Value::Array(v) if v.len()==2 => Some([number(&v[0])?,number(&v[1])?]), _ => None } }
fn json<T: serde::de::DeserializeOwned>(p: &Prim, key: &str) -> Result<Option<T>> { match get(p,key) { None => Ok(None), Some(Value::String(s)) => serde_json::from_str(s).map(Some).map_err(|e| Error(e.to_string())), _ => Err(error("invalid editor property")) } }
fn fresh(kind: &str, name: &str) -> Prim { Prim { specifier:"def".into(),kind:kind.into(),name:name.into(),..Prim::default() } }
fn unique(children: &[Prim], prefix: &str) -> String { (1..).map(|i|format!("{prefix}{i}")).find(|n| !children.iter().any(|p| &p.name==n)).unwrap() }
fn named(p: &mut Prim, name: &str) { p.name=name.into(); p.properties.remove("displayName"); }
fn strip_display_names(p: &mut Prim) { p.properties.remove("displayName"); for child in &mut p.children { strip_display_names(child); } }
fn scope(p: &Prim) -> Option<&Prim> {
    p.children.iter().find(|n| n.kind=="Scope" && n.name=="Animation" && n.specifier=="def")
}
fn token<'a>(p: &'a Prim, key: &str) -> Result<&'a str> {
    match get(p,key) {
        Some(Value::String(s)) => Ok(s),
        _ => Err(Error(format!("{}: invalid {key}", p.name))),
    }
}
fn scalar(v: &Value) -> Result<f32> {
    if let Value::Atom(s)=v {
        if let Ok(f)=s.parse::<f32>() {
            if f.is_finite() {return Ok(f);}
        }
    }
    Err(error("expected finite animation value"))
}
fn extrapolation(p:&Prim,key:&str)->Result<motion::PostExtrapolation>{
    match token(p,key)? {
        "Hold"=>Ok(motion::PostExtrapolation::Hold),
        "Slope"=>Ok(motion::PostExtrapolation::Slope),
        _=>Err(error("invalid extrapolation")),
    }
}
#[derive(serde::Serialize,serde::Deserialize)]
struct TimedKey {
    time:f32,
    #[serde(flatten)]
    key:motion::ScalarKey,
}
// Scenic parses object literals inside arrays as maps. Direct commit keeps raw atoms.
fn key_value(v:&Value)->Result<serde_json::Value>{
    match v {
        Value::Atom(s)=>serde_json::from_str(s).map_err(|e| Error(e.to_string())),
        Value::String(s)=>Ok(serde_json::Value::String(s.clone())),
        Value::Array(a)=>a.iter().map(key_value).collect::<Result<Vec<_>>>().map(serde_json::Value::Array),
        Value::Map(m)=>{
            let mut obj=serde_json::Map::new();
            for (k,v) in m {obj.insert(k.clone(),key_value(v)?);}
            Ok(serde_json::Value::Object(obj))
        }
        _=>Err(error("invalid key object")),
    }
}
use motion::{ScalarCurve,ScalarKey,Time,PostExtrapolation};
fn checked_time(t:f32)->Result<Time>{
    if !t.is_finite() || t<1. {return Err(error("unsupported key time"));}
    Ok(Time::new(t))
}
fn components(v:&Value)->Vec<&Value>{
    match v {Value::Tuple(a)|Value::Array(a)=>a.iter().flat_map(components).collect(),_=>vec![v]}
}
fn numeric(v:&Value)->Result<f32>{
    match v {Value::Atom(a) if a=="true"=>Ok(1.),Value::Atom(a) if a=="false"=>Ok(0.),_=>scalar(v)}
}
/// Empty component slots are never inserted into Animation.scalar_channels.
pub fn attribute_curves(doc:&scenic::Document,p:&Prim,name:&str)->Result<Vec<Option<ScalarCurve>>>{
    use scenic::animation::{Infinity,Interpolation as I};
    let mode=|m|match m {Infinity::Hold=>PostExtrapolation::Hold,Infinity::Slope=>PostExtrapolation::Slope};
    let narrow=|v:f64|if (v as f32).is_finite(){Ok(v as f32)}else{Err(error("key exceeds editor precision"))};
    doc.attribute_animation(p,name)?.tracks.into_iter().map(|track|{
        if track.keys.is_empty(){return Ok(None);}
        let mut curve=ScalarCurve{pre:mode(track.pre),post:mode(track.post),discrete:track.discrete,..Default::default()};
        for k in track.keys {
            let time=checked_time(narrow(k.time)?)?;
            let key=ScalarKey{
                value:narrow(k.value)?,split:k.split,
                incoming:[narrow(k.incoming[0])?,narrow(k.incoming[1])?],
                outgoing:[narrow(k.outgoing[0])?,narrow(k.outgoing[1])?],
                interpolation:match k.interpolation{I::Hold=>motion::Interpolation::Hold,I::Linear=>motion::Interpolation::Linear,I::Bezier=>motion::Interpolation::Bezier},
            };
            if curve.keys.insert(time,key).is_some(){return Err(error("editor cannot distinguish these key times"));}
        }
        Ok(Some(curve))
    }).collect()
}
fn encode_curve(name:&str,channels:&[Option<&ScalarCurve>],base:&[f64])->Result<Prim>{
    let tracks:Vec<_>=channels.iter().map(|slot|slot.map(|c|scenic::animation::Track{
        pre:motion::core_mode(c.pre),post:motion::core_mode(c.post),discrete:c.discrete,
        keys:c.keys.iter().map(motion::core_key).collect(),
    }).unwrap_or_default()).collect();
    scenic::animation::curve_prim_with_base(name,&tracks,base)
}
/// Default mapping for scalar, vector, colour and NURBS attributes.
pub fn attribute_paths(owner:&Prim,relative:&str,name:&str)->Vec<String>{
    let Some(prop)=owner.properties.get(name) else{return vec![]};
    let prefix=match (owner.kind.as_str(),get(owner,"id")){
        ("NURBS",Some(Value::Atom(id)))=>format!("curve/{id}/"),
        _ if relative.is_empty()=>String::new(),
        _=>format!("{relative}/"),
    };
    let n=components(&prop.value).len();
    let attr=name.replace('.',"/");
    let labels=if matches!(name,"fill"|"stroke"|"color"|"tint") || prop.type_name.starts_with("color") || prop.type_name.starts_with("uchar") {["r","g","b","a"]}else{["x","y","z","w"]};
    (0..n).map(|i|match (owner.kind.as_str(),name){
        ("NURBS","points")=>format!("{prefix}cv/{}/{}",i/2,labels[i%2]),
        ("NURBS","weights")=>format!("{prefix}cv/{i}/weight"),
        _ if n==1=>format!("{prefix}{attr}"),
        _ if n<=4=>format!("{prefix}{attr}/{}",labels[i]),
        _=>format!("{prefix}{attr}/{i}"),
    }).collect()
}
fn write_base(v:&mut Value,ty:&str,values:&mut impl Iterator<Item=Option<f32>>)->Result<()>{
    match v {
        Value::Array(a)|Value::Tuple(a)=>for x in a {write_base(x,ty,values)?;},
        _=>if let Some(Some(f))=values.next(){
            if !f.is_finite(){return Err(error("invalid base value"));}
            if numeric(v).ok()==Some(f){return Ok(());}
            *v=if ty.starts_with("bool"){atom(f>=0.5)}else if ty.starts_with("uchar") || ty.starts_with("color3c") || ty.starts_with("color4c"){atom(f.round().clamp(0.,255.) as u8)}
                else if ty.starts_with("int") || ty.starts_with("uint"){atom(f.round())}else{atom(f)};
        }
    }
    Ok(())
}
fn attrs(p:&Prim)->Vec<String>{
    p.properties.keys().filter(|k|!k.ends_with(".timesamples")).cloned().collect()
}
fn objects(p:&mut Prim)->impl Iterator<Item=&mut Prim>{
    p.children.iter_mut().filter(|c|c.kind!="UiKey" && !(c.kind=="Scope" && c.name=="Animation"))
}
fn load_attrs<D:ScenicData>(doc:&scenic::Document,p:&mut Prim,rel:&str,a:&mut Animation)->Result<()>{
    let refs:Vec<_>=p.properties.keys().filter_map(|s|s.strip_suffix(".timesamples").map(str::to_owned)).collect();
    for name in refs{
        let curves=attribute_curves(doc,p,&name)?;
        let paths=D::attribute_channels(p,rel,&name);
        if paths.len()!=curves.len(){return Err(error("attribute binding dimension mismatch"));}
        let base=doc.attribute_animation(p,&name)?.base;
        for ((path,c),v) in paths.into_iter().zip(curves).zip(base){
            a.defaults.insert(path.clone(),v as f32);
            if let Some(c)=c{
                if a.scalar_channels.insert(path,c).is_some(){return Err(error("duplicate animated attribute"));}
            }
        }
        p.properties.remove(&format!("{name}.timesamples"));
    }
    for child in objects(p){
        let path=format!("{rel}/{}",child.name);
        load_attrs::<D>(doc,child,path.trim_start_matches('/'),a)?;
    }
    Ok(())
}
fn bind_attrs<D:ScenicData>(p:&mut Prim,rel:&str,a:&Animation,scope:&mut Prim,root:&str,remaining:&mut std::collections::BTreeSet<String>)->Result<()>{
    p.properties.retain(|k,_|!k.ends_with(".timesamples"));
    for name in attrs(p){
        let paths=D::attribute_channels(p,rel,&name);
        if !paths.iter().any(|s|a.defaults.contains_key(s)||a.scalar_channels.contains_key(s)){continue;}
        let prop=p.properties.get(&name).ok_or_else(||error("missing attribute"))?;
        if paths.len()!=components(&prop.value).len(){return Err(error("bad channel mapping"));}


        let slots:Vec<_>=paths.iter().map(|s|a.scalar_channels.get(s)).collect();
        if slots.iter().all(Option::is_none){continue;}
        for s in &paths {if a.scalar_channels.contains_key(s) && !remaining.remove(s){return Err(Error(format!("ambiguous channel {s}")));}}
        let stem=format!("{}{name}_animation",if rel.is_empty(){String::new()}else{format!("{rel}_")});
        let clean:String=stem.chars().map(|x|if x.is_ascii_alphanumeric(){x}else{'_'}).collect();
        let id=scenic::unique_name(&clean,|s|scope.children.iter().any(|c|c.name==s));
        let base=components(&prop.value).into_iter().map(|v|numeric(v).map(f64::from)).collect::<Result<Vec<_>>>()?;
        scope.children.push(encode_curve(&id,&slots,&base)?);
        scenic::animation::bind_curve(p,&name,&format!("{root}/Animation/{id}"))?;
    }
    for child in objects(p){
        let path=format!("{rel}/{}",child.name);
        bind_attrs::<D>(child,path.trim_start_matches('/'),a,scope,root,remaining)?;
    }
    Ok(())
}
fn migrate_nurbs(p:&mut Prim,a:&Animation){
    if p.kind=="NURBS" && let Some(Value::Atom(id))=get(p,"id"){
        let prefix=format!("curve/{id}/");
        for (attr,ty) in [("transform.rotation","float"),("transform.position","float2"),("transform.pivot","float2"),("transform.scale","float2"),("fill_enabled","bool"),("stroke_enabled","bool")]{
            if p.properties.contains_key(attr){continue;}
            let path=format!("{prefix}{}",attr.replace('.',"/"));
            if ty=="float2"{
                if let (Some(x),Some(y))=(a.defaults.get(&format!("{path}/x")),a.defaults.get(&format!("{path}/y"))){
                    set(p,attr,ty,Value::Tuple(vec![atom(x),atom(y)]));
                }
            }else if let Some(&x)=a.defaults.get(&path){set(p,attr,ty,if ty=="bool"{atom(x>=0.5)}else{atom(x)});}
        }
    }
    for c in objects(p){migrate_nurbs(c,a);}
}
fn apply_bases<D:ScenicData>(p:&mut Prim,rel:&str,a:&Animation,pending:&mut std::collections::BTreeSet<String>)->Result<()>{
    for name in attrs(p){
        let paths=D::attribute_channels(p,rel,&name);
        if !paths.iter().any(|s|pending.contains(s)){continue;}
        let prop=p.properties.get_mut(&name).ok_or_else(||error("missing base attribute"))?;
        if paths.len()!=components(&prop.value).len(){return Err(error("bad base binding"));}
        let mut vals=paths.iter().map(|s|if pending.remove(s){a.defaults.get(s).copied()}else{None});
        write_base(&mut prop.value,&prop.type_name,&mut vals)?;
    }
    for c in objects(p){
        let path=format!("{rel}/{}",c.name);
        apply_bases::<D>(c,path.trim_start_matches('/'),a,pending)?;
    }
    Ok(())
}
fn project<D:ScenicData>(p:&mut Prim,a:&Animation)->Result<()>{
    migrate_nurbs(p,a);
    D::prepare_attributes(p,a)?;
    let mut pending=a.defaults.keys().cloned().collect();
    apply_bases::<D>(p,"",a,&mut pending)?;
    if let Some(path)=pending.first(){return Err(Error(format!("unbound object attribute: {path}")));}
    Ok(())
}
impl<D:ScenicData> Layer<D>{
    /// Commit the evaluated value before dropping the channel. Failure leaves the layer intact.
    pub fn remove_attribute_curve(&mut self,path:&str,time:f32)->Result<bool>{
        let Some(curve)=self.animation.scalar_channels.get(path) else{return Ok(false)};
        let value=curve.sample_at(time).ok_or_else(||error("invalid curve time"))?;
        let key=self.keys.get_mut(&1).ok_or_else(||error("missing base key"))?;
        let mut p=fresh("Layer","Layer");
        key.data.write_data(&mut p)?;
        let mut a=self.animation.clone();
        a.scalar_channels.remove(path);
        a.defaults.insert(path.into(),value);
        project::<D>(&mut p,&a)?;
        key.data=D::read_data(&p)?;
        self.animation=a;
        Ok(true)
    }
}

fn read_animation(layer:&Prim)->Result<Animation>{
    let Some(a)=scope(layer) else {let mut legacy:Animation=json(layer,"uiAnimation")?.unwrap_or_default();
        legacy.prune_empty_channels();
        return Ok(legacy)};
    let mut out=Animation {defaults:json(a,"defaults")?.unwrap_or_default(),..Default::default()};
    for p in a.children.iter().filter(|p|p.kind=="AnimationCurve" && p.specifier=="def"){
        let path=token(p,"path")?;
        let mut curve=motion::ScalarCurve {
            constant:get(p,"constant").map(scalar).transpose()?,
            discrete:flag(p,"discrete",false),
            pre:extrapolation(p,"pre")?,post:extrapolation(p,"post")?,
            ..Default::default()
        };
        let Some(Value::Array(keys))=get(p,"keys") else {return Err(error("expected animation keys array"))};
        for v in keys {
            let TimedKey{time,key}=serde_json::from_value(key_value(v)?).map_err(|e|Error(format!("{path}: {e}")))?;
            if !time.is_finite() || time<1. || curve.keys.insert(motion::Time::new(time),key).is_some(){
                return Err(Error(format!("{path}: invalid or duplicate key time {time}")));
            }
        }
        if out.scalar_channels.insert(path.into(),curve).is_some(){return Err(error("duplicate animation path"));}
    }
    out.prune_empty_channels();
    Ok(out)
}
fn read_key<D: ScenicData>(p:&Prim)->Result<Key<D>>{
    // New files default to Motion; uiTween is only a legacy discriminator.
    let legacy=get(p,"uiTween").is_some();
    let mode=if get(p,"tween").is_some(){Some(token(p,"tween")?)}else if legacy{None}else{Some("Motion")};
    let tween=match mode {Some("Classic"|"Motion")=>true,Some("None")=>false,Some(_)=>return Err(error("invalid tween mode")),None=>flag(p,"uiTween",false)};
    let Some(a)=scope(p) else {
        return Ok(Key{data:D::read_data(p)?,tween,motion:match mode {Some("Motion")=>Some(json::<Option<motion::MotionCurve>>(p,"uiMotion")?.flatten().unwrap_or_default()),Some(_)=>None,None=>json::<Option<motion::MotionCurve>>(p,"uiMotion")?.flatten()},
            motion_channels:json(p,"uiMotionChannels")?.unwrap_or_default()});
    };
    let mut data=p.clone();
    data.children.retain(|c|c.name!="Animation");
    let mut k=Key{data:D::read_data(&data)?,tween,motion:None,motion_channels:BTreeMap::new()};
    for c in a.children.iter().filter(|c|c.kind=="MotionChannel" && c.specifier=="def"){
        let Some(Value::Tuple(h))=get(c,"handles") else {return Err(error("missing motion handles"))};
        if h.len()!=4 {return Err(error("expected four motion handles"));}
        let curve=motion::MotionCurve([scalar(&h[0])?,scalar(&h[1])?,scalar(&h[2])?,scalar(&h[3])?],extrapolation(c,"post")?);
        let old=if get(c,"path").is_some(){k.motion_channels.insert(token(c,"path")?.into(),curve)}else{k.motion.replace(curve)};
        if old.is_some(){return Err(error("duplicate motion channel"));}
    }
    match mode {Some("Motion")=>{k.motion.get_or_insert_with(Default::default);},Some(_)=>{k.motion=None;},None=>{}}
    Ok(k)
}
fn channel(a:&Prim,old:&[Prim],kind:&str,path:Option<&str>)->Prim{
    let mut p=old.iter().find(|p|p.kind==kind && p.specifier=="def" && token(p,"path").ok()==path)
        .cloned().unwrap_or_else(||fresh(kind,""));
    if p.name.is_empty() || a.children.iter().any(|c|c.name==p.name){
        let mut base:String=path.unwrap_or("Motion").chars().map(|c|if c.is_ascii_alphanumeric(){c}else{'_'}).collect();
        if !scenic::is_identifier(&base){base.insert_str(0,"curve_");}
        p.name=scenic::unique_name(&base,|s|a.children.iter().chain(old).any(|c|c.name==s));
    }
    if let Some(s)=path {set(&mut p,"path","token",Value::String(s.into()));}
    p
}
fn write_key<D:ScenicData>(k:&Key<D>,p:&mut Prim,animation:Option<(&Animation,&str)>)->Result<()>{
    let mut a=scope(p).cloned().unwrap_or_else(||fresh("Scope","Animation"));
    p.children.retain(|c|!(c.kind=="Scope" && c.name=="Animation" && c.specifier=="def"));
    k.data.write_data(p)?;
    for key in ["uiAnimation","uiMotion","uiMotionChannels"] {p.properties.remove(key);}
    p.properties.remove("uiTween");
    p.properties.remove("tween");
    if !k.tween {set(p,"tween","token",Value::String("None".into()));}
    else if k.motion.is_none(){set(p,"tween","token",Value::String("Classic".into()));}
    let old=std::mem::take(&mut a.children);
    a.children.extend(old.iter().filter(|c|c.specifier!="def" || !(c.kind=="MotionChannel" || (animation.is_some() && c.kind=="AnimationCurve"))).cloned());
    if let Some((original,root))=animation {
        let mut anim=original.clone();
        anim.prune_empty_channels();
        a.properties.remove("defaults");
        a.children.retain(|c|!(c.kind.starts_with("AnimationCurve") && c.kind.ends_with('f') && c.specifier=="def"));
        project::<D>(p,&anim)?;
        let mut remaining=anim.scalar_channels.keys().cloned().collect();
        bind_attrs::<D>(p,"",&anim,&mut a,root,&mut remaining)?;
        if let Some(path)=remaining.first(){return Err(Error(format!("unbound animated attribute: {path}")));}
    }
    for (path,m) in k.motion.iter().filter(|m|**m!=motion::MotionCurve::default()).map(|m|(None,m)).chain(k.motion_channels.iter().map(|(s,m)|(Some(s.as_str()),m))){
        let mut c=channel(&a,&old,"MotionChannel",path);
        set(&mut c,"handles","float4",Value::Tuple(m.0.iter().map(atom).collect()));
        set(&mut c,"post","token",Value::String(format!("{:?}",m.1)));
        a.children.push(c);
    }
    if !a.properties.is_empty() || !a.children.is_empty() || !a.metadata.is_empty(){p.children.push(a);}
    Ok(())
}
impl<D: ScenicData> Document<D> {
    pub fn from_scenic(source: scenic::Document) -> Result<Self> {
        source.validate_names()?;
        let root = source.roots.iter().find(|p|p.kind=="Document" && p.specifier=="def").ok_or_else(||error("missing Document"))?;
        let mut scenes=Vec::new();
        for s in root.children.iter().filter(|p|p.kind=="Scene" && p.specifier=="def") {
            let mut layers=Vec::new();
            for l in s.children.iter().filter(|p|p.kind=="Layer" && p.specifier=="def") {
                let mut animation=read_animation(l)?;
                let mut data=l.clone();
                load_attrs::<D>(&source,&mut data,"",&mut animation)?;
                project::<D>(&mut data,&animation)?;
                let mut keys=BTreeMap::from([(1,read_key(&data)?)]);
                for k in l.children.iter().filter(|p|p.kind=="UiKey") { let f=get(k,"frame").and_then(number).filter(|f|*f>1).ok_or_else(||error("invalid key frame"))?; if keys.insert(f,read_key(k)?).is_some(){return Err(error("duplicate key frame"));} }
                layers.push(Layer { name:name(l),visible:flag(l,"visible",true),locked:flag(l,"locked",false),header_color:match get(l,"uiLayerColor"){Some(Value::Tuple(v)) if v.len()==3 => (||Some([u8::try_from(number(&v[0])?).ok()?,u8::try_from(number(&v[1])?).ok()?,u8::try_from(number(&v[2])?).ok()?]))(),_=>None},keys,animation,scenic_source:Some(l.clone()) });
            }
            let timing=pair(s,"timing").unwrap_or([1,120]);
            if timing[0]!=1 || timing[1]==0 {return Err(error("editor requires timing starting at frame 1"));}
            let regions=json::<Vec<regions::TimingRegion>>(s,"timingRegions")?.unwrap_or_default();
            scenes.push(Scene { regions,name:name(s),frames:timing[1],layers,scenic_source:Some(s.clone()) });
        }
        let first=root.children.iter().find(|p|p.kind=="Scene");
        let size=pair(root,"size").or_else(||first.and_then(|s|pair(s,"size"))).unwrap_or([1920,1080]);
        let fps=get(root,"fps").or_else(||first.and_then(|s|get(s,"fps"))).and_then(|v| match v {Value::Atom(s)=>s.parse::<f64>().ok().filter(|f|f.is_finite()&&*f>=1.&&*f<=u32::MAX as f64),_=>None});
        for s in root.children.iter().filter(|p|p.kind=="Scene" && p.specifier=="def") {
            if get(s,"size").is_some() && pair(s,"size")!=Some(size) {return Err(error("different scene sizes are not supported by this editor"));}
            if let Some(v)=get(s,"fps") { let rate=match v {Value::Atom(a)=>a.parse::<f64>().ok(),_=>None}; if rate!=fps || rate.is_none(){return Err(error("different scene FPS is not supported by this editor"));} }
        }
        if get(root,"fps").is_some() && fps.is_none(){return Err(error("invalid document FPS"));}
        validate_editor_names(&scenes)?;
        Ok(Self {title:name(root),size,fps,scenes,scenic_source:Some(source)})
    }
    pub fn parse_scenic(text: &str) -> Result<Self> { Self::from_scenic(scenic::parse(text)?) }
    pub fn to_scenic(&self) -> Result<scenic::Document> {
        validate_editor_names(&self.scenes)?;
        let mut out=self.scenic_source.clone().unwrap_or_default();
        let index=out.roots.iter().position(|p|p.kind=="Document"&&p.specifier=="def");
        let mut root=index.map(|i|out.roots[i].clone()).unwrap_or_else(||fresh("Document","Document"));
        root.properties.remove("displayName"); set(&mut root,"size","int2",Value::Tuple(self.size.iter().map(|v|atom(*v)).collect()));
        if let Some(f)=self.fps {set(&mut root,"fps","float",atom(f));} else {root.properties.remove("fps");}
        root.children.retain(|p|p.kind!="Scene"||p.specifier!="def");
        let reserved:Vec<_>=self.scenes.iter().filter_map(|s|s.scenic_source.clone()).collect();
        for s in &self.scenes {
            let mut p=s.scenic_source.clone().unwrap_or_else(||fresh("Scene",&unique(&[root.children.clone(),reserved.clone()].concat(),"Scene")));
            named(&mut p,&s.name);set(&mut p,"timing","int2",Value::Tuple(vec![atom(1),atom(s.frames)]));
            set(&mut p,"size","int2",Value::Tuple(self.size.iter().map(|v|atom(*v)).collect()));
            if let Some(f)=self.fps {set(&mut p,"fps","float",atom(f));}else{p.properties.remove("fps");}
            if s.regions.is_empty(){p.properties.remove("timingRegions");}else{set(&mut p,"timingRegions","json",Value::String(serde_json::to_string(&s.regions).map_err(|e|Error(e.to_string()))?));}
            p.children.retain(|n|n.kind!="Layer"||n.specifier!="def");
            let reserved:Vec<_>=s.layers.iter().filter_map(|l|l.scenic_source.clone()).collect();
            for l in &s.layers {
                let mut q=l.scenic_source.clone().unwrap_or_else(||fresh("Layer",&unique(&[p.children.clone(),reserved.clone()].concat(),"Layer")));
                named(&mut q,&l.name);set(&mut q,"visible","bool",atom(l.visible));set(&mut q,"locked","bool",atom(l.locked));
                if let Some(c)=l.header_color{set(&mut q,"uiLayerColor","color3c",Value::Tuple(c.into_iter().map(atom).collect()));}else{q.properties.remove("uiLayerColor");}
                let old=q.children.clone();q.children.retain(|n|n.kind!="UiKey");
                let layer_path=format!("/{}/{}/{}",root.name,p.name,q.name);
                write_key(l.keys.get(&1).ok_or_else(||error("missing first key"))?,&mut q,Some((&l.animation,&layer_path)))?;
                for (&f,k) in l.keys.range(2..) {let mut n=old.iter().find(|n|n.kind=="UiKey"&&get(n,"frame").and_then(number)==Some(f)).cloned().unwrap_or_else(||fresh("UiKey",&unique(&q.children,"Key")));set(&mut n,"frame","uint",atom(f));write_key(k,&mut n,None)?;q.children.push(n);}
                p.children.push(q);
            }
            root.children.push(p);
        }
        if let Some(i)=index {out.roots[i]=root;}else{out.roots.push(root);} for p in &mut out.roots { strip_display_names(p); } organize_layer_animation(&mut out,|p|p.kind=="Layer")?; out.validate_names()?; Ok(out)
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

/// Place referenced curves under the nearest application-designated layer.
/// Call after arranging the final hierarchy, or before flattening it for editing.
/// Shared curves are copied per layer; references within a layer share one copy.
pub fn organize_layer_animation(doc:&mut scenic::Document,is_layer:impl Fn(&Prim)->bool)->Result<()> {
    use std::collections::{BTreeMap,BTreeSet};
    fn scan(p:&Prim,parent:&str,layer:Option<&str>,is_layer:&impl Fn(&Prim)->bool,curves:&mut BTreeMap<String,Prim>,refs:&mut BTreeSet<(String,String)>) {
        let path=format!("{parent}/{}",p.name);
        let layer=if is_layer(p){Some(path.as_str())}else{layer};
        if p.kind.starts_with("AnimationCurve") && p.kind.ends_with('f'){curves.insert(path.clone(),p.clone());}
        if let Some(l)=layer {for (k,v) in &p.properties {if k.ends_with(".timesamples"){if let Value::Path(s)=&v.value{refs.insert((l.to_owned(),s.clone()));}}}}
        for c in &p.children{scan(c,&path,layer,is_layer,curves,refs);}
    }
    fn at<'a>(nodes:&'a mut [Prim],parts:&[&str])->Option<&'a mut Prim>{let (head,tail)=parts.split_first()?;let p=nodes.iter_mut().find(|p|p.name==*head)?;if tail.is_empty(){Some(p)}else{at(&mut p.children,tail)}}
    fn rewrite(p:&mut Prim,parent:&str,layer:Option<&str>,is_layer:&impl Fn(&Prim)->bool,map:&BTreeMap<(String,String),String>){
        let path=format!("{parent}/{}",p.name);let layer=if is_layer(p){Some(path.as_str())}else{layer};
        if let Some(l)=layer{for (k,v) in &mut p.properties{if k.ends_with(".timesamples"){if let Value::Path(s)=&mut v.value{if let Some(n)=map.get(&(l.to_owned(),s.clone())){*s=n.clone();}}}}}
        for c in &mut p.children{rewrite(c,&path,layer,is_layer,map);}
    }
    fn prune(p:&mut Prim,parent:&str,removed:&BTreeSet<String>){let path=format!("{parent}/{}",p.name);p.children.retain(|c|!removed.contains(&format!("{path}/{}",c.name)));for c in &mut p.children{prune(c,&path,removed);}p.children.retain(|c|!(c.kind=="Scope"&&c.name=="Animation"&&c.children.is_empty()&&c.properties.is_empty()&&c.metadata.is_empty()));}
    let mut out=doc.clone();let mut curves=BTreeMap::new();let mut refs=BTreeSet::new();
    for p in &out.roots{scan(p,"",None,&is_layer,&mut curves,&mut refs);}
    let mut map=BTreeMap::new();let mut removed=BTreeSet::new();let mut retained=BTreeSet::new();
    for (layer,old) in refs{let Some(curve)=curves.get(&old) else{continue};let target=format!("{layer}/Animation");if old.rsplit_once('/').map(|(p,_)|p)==Some(target.as_str()){retained.insert(old.clone());continue;}
        let p=at(&mut out.roots,&layer.trim_start_matches('/').split('/').collect::<Vec<_>>()).ok_or_else(||error("missing animation layer"))?;
        let i=match p.children.iter().position(|c|c.name=="Animation"){Some(i)=>i,None=>{p.children.push(fresh("Scope","Animation"));p.children.len()-1}};
        let a=&mut p.children[i];if a.kind!="Scope"{return Err(error("Animation name reserved for layer scope"));}
        let mut c=curve.clone();c.name=scenic::unique_name(&c.name,|n|a.children.iter().any(|q|q.name==n));let new=format!("{target}/{}",c.name);a.children.push(c);map.insert((layer,old.clone()),new);removed.insert(old);
    }
    // Keep curves referenced from outside the designated layers or by other properties.
    fn protect(p:&Prim,layer:bool,is_layer:&impl Fn(&Prim)->bool,removed:&mut BTreeSet<String>){let layer=layer||is_layer(p);for (k,v) in &p.properties{if let Value::Path(s)=&v.value{if !layer||!k.ends_with(".timesamples"){removed.remove(s);}}}for c in &p.children{protect(c,layer,is_layer,removed);}}
    for p in &out.roots{protect(p,false,&is_layer,&mut removed);}for s in retained{removed.remove(&s);}
    for p in &mut out.roots{rewrite(p,"",None,&is_layer,&map);prune(p,"",&removed);}out.validate_names()?;*doc=out;Ok(())
}

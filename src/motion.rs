//! Cubic easing evaluator ported from AniCraft R415.
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,PartialEq,Serialize,Deserialize)]
#[serde(from="MotionCurveData",into="MotionCurveData")]
pub struct MotionCurve(pub [f32;4],pub PostExtrapolation);
#[derive(Clone,Copy,Debug,Default,PartialEq,Serialize,Deserialize)]
pub enum PostExtrapolation {#[default] Hold,Slope}
#[derive(Clone,Copy,Serialize,Deserialize)]
#[serde(untagged)]
enum MotionCurveData {Legacy([f32;4]),Extended {handles:[f32;4],post:PostExtrapolation}}
impl From<MotionCurveData> for MotionCurve {fn from(v:MotionCurveData)->Self {match v {MotionCurveData::Legacy(h)=>Self(h,PostExtrapolation::Hold),MotionCurveData::Extended{handles,post}=>Self(handles,post)}}}
impl From<MotionCurve> for MotionCurveData {fn from(v:MotionCurve)->Self {Self::Extended{handles:v.0,post:v.1}}}
impl Default for MotionCurve {fn default()->Self {Self([0.25,0.25,0.75,0.75],PostExtrapolation::Hold)}}
impl MotionCurve {pub fn sample(self,t:f32)->f32 {if t>1. {return 1.+(t-1.)*self.end_slope();}let [x1,y1,x2,y2]=self.0;cubic_bezier(t.clamp(0.,1.),x1,y1,x2,y2)}}
impl MotionCurve {pub fn end_slope(self)->f32 {
    if self.1!=PostExtrapolation::Slope {return 0.;}
    let [x1,y1,x2,y2]=self.0;
    for (x,y) in [(x2,y2),(x1,y1),(0.,0.)] {let dx=1.-x;if dx>1e-6 {let slope=(1.-y)/dx;return if slope.is_finite(){slope}else{0.};}if (1.-y).abs()>1e-6 {return 0.;}}
    0.
}}
fn cubic_bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if ![x1, y1, x2, y2].iter().all(|v| v.is_finite()) {
        return x;
    }
    // x control points must stay in [0, 1] so x(t) is monotonic.
    let (x1, x2) = (x1.clamp(0.0, 1.0), x2.clamp(0.0, 1.0));
    let s = solve_monotonic(f64::from(x), [0.0, f64::from(x1), f64::from(x2), 1.0]);
    bez(s, [0.0, f64::from(y1), f64::from(y2), 1.0]) as f32
}

fn bez(t: f64, p: [f64; 4]) -> f64 {
    let mt = 1.0 - t;
    mt * mt * mt * p[0] + 3.0 * mt * mt * t * p[1] + 3.0 * mt * t * t * p[2] + t * t * t * p[3]
}

fn dbez(t: f64, p: [f64; 4]) -> f64 {
    let mt = 1.0 - t;
    3.0 * mt * mt * (p[1] - p[0]) + 6.0 * mt * t * (p[2] - p[1]) + 3.0 * t * t * (p[3] - p[2])
}

/// The parameter where the Bézier `p` (non-decreasing: its inner points lie between its ends)
/// reaches `x`: Newton steps kept inside a shrinking bracket, halving when a step leaves it.
fn solve_monotonic(x: f64, p: [f64; 4]) -> f64 {
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    let span = p[3] - p[0];
    let mut s = if span > 1e-12 { ((x - p[0]) / span).clamp(0.0, 1.0) } else { 0.5 };
    for _ in 0..48 {
        let err = bez(s, p) - x;
        if err.abs() < 1e-10 {
            break;
        }
        if err < 0.0 {
            lo = s;
        } else {
            hi = s;
        }
        let d = dbez(s, p);
        let next = if d.abs() > 1e-12 { s - err / d } else { f64::NAN };
        s = if next > lo && next < hi { next } else { 0.5 * (lo + hi) };
    }
    s
}

/// Independent scalar animation, in scene frames and native channel units.
/// Positive finite time in frames. The integer ceiling is only for legacy
/// timeline extent queries, never for evaluation or key identity.
#[derive(Clone,Copy,Debug,PartialEq,PartialOrd)]
pub struct Time(f32,u32);
impl Time {
    pub fn new(t:f32)->Self {
        assert!(t.is_finite() && t>=1.);
        Self(t,t.ceil() as u32)
    }
    pub fn get(self)->f32{self.0}
    pub fn frame(self)->u32{self.0.round() as u32}
}
impl Eq for Time {}
impl Ord for Time {fn cmp(&self,o:&Self)->std::cmp::Ordering{self.0.total_cmp(&o.0)}}
impl From<u32> for Time {fn from(t:u32)->Self{Self::new(t.max(1) as f32)}}
impl Serialize for Time{
    fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{s.collect_str(&self.0)}
}
impl<'de> Deserialize<'de> for Time {
    fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
        let t=String::deserialize(d)?.parse::<f32>().map_err(serde::de::Error::custom)?;
        if !t.is_finite() || t<1. {return Err(serde::de::Error::custom("Invalid key time"))}
        Ok(Self::new(t))
    }
}
#[derive(Clone,Debug,Default,PartialEq,Serialize,Deserialize)]
#[serde(transparent)]
pub struct KeyMap(std::collections::BTreeMap<Time,ScalarKey>);
impl std::ops::Deref for KeyMap {
    type Target=std::collections::BTreeMap<Time,ScalarKey>;
    fn deref(&self)->&Self::Target{&self.0}
}
impl std::ops::DerefMut for KeyMap{fn deref_mut(&mut self)->&mut Self::Target{&mut self.0}}
impl FromIterator<(Time,ScalarKey)> for KeyMap{
    fn from_iter<I:IntoIterator<Item=(Time,ScalarKey)>>(i:I)->Self{Self(i.into_iter().collect())}
}
impl KeyMap {
    pub fn keys(&self)->impl DoubleEndedIterator<Item=&u32>{self.0.keys().map(|t|&t.1)}
    pub fn times(&self)->impl DoubleEndedIterator<Item=&Time>{self.0.keys()}
    pub fn entry(&mut self,t:impl Into<Time>)->std::collections::btree_map::Entry<'_,Time,ScalarKey>{self.0.entry(t.into())}
    pub fn insert(&mut self,t:impl Into<Time>,k:ScalarKey)->Option<ScalarKey>{self.0.insert(t.into(),k)}
}
#[derive(Clone,Debug,Default,PartialEq,Serialize,Deserialize)]
pub struct ScalarCurve {
    pub keys:KeyMap,
    #[serde(default,skip_serializing_if="Option::is_none")] pub constant:Option<f32>,
    #[serde(default)] pub discrete:bool,
    #[serde(default)] pub pre:PostExtrapolation,
    #[serde(default)] pub post:PostExtrapolation,
}
#[derive(Clone,Copy,Debug,PartialEq,Serialize,Deserialize)]
pub struct ScalarKey {
    #[serde(default)] pub split:bool,
    pub value:f32,
    #[serde(default)] pub interpolation:Interpolation,
    /// Handle offsets in frames and native value units.
    pub incoming:[f32;2],
    pub outgoing:[f32;2],
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Serialize,Deserialize)]
pub enum Interpolation {Hold,#[default] Linear,Bezier}
impl ScalarKey {pub fn new(value:f32)->Self {Self{split:false,value,interpolation:Interpolation::Linear,incoming:[-1.,0.],outgoing:[1.,0.]}}}
impl ScalarCurve {
    pub fn delete_key(&mut self,time:&Time){
        if let Some(key)=self.keys.remove(time) {if self.keys.is_empty(){self.constant=Some(key.value);}}
    }
    pub fn sample(&self,frame:u32)->Option<f32> {self.sample_at(frame as f32)}
    pub fn sample_at(&self,t:f32)->Option<f32> {
        if !t.is_finite(){return None}
        let frame=Time::new(t.max(1.));
        let Some((&first,initial))=self.keys.first_key_value() else{return self.constant};
        if frame<=first {
            let slope=if !self.discrete && self.pre==PostExtrapolation::Slope {
                self.keys.iter().nth(1).map_or(0.,|(&next,b)|match initial.interpolation {
                    Interpolation::Hold=>0.,
                    Interpolation::Linear=>(b.value-initial.value)/(next.get()-first.get()),
                    Interpolation::Bezier=>if initial.outgoing[0].abs()>1e-6 {initial.outgoing[1]/initial.outgoing[0]}else{0.}
                })
            }else{0.};
            return Some(initial.value-(first.get()-frame.get())*if slope.is_finite(){slope}else{0.})
        }
        let (&start,a)=self.keys.range(..=frame).next_back()?;
        if frame==start{return Some(a.value);}
        if let Some((&end,b))=self.keys.range((std::ops::Bound::Excluded(start),std::ops::Bound::Unbounded)).next(){
            let dt=end.get()-start.get();let x=frame.get()-start.get();
            return Some(match if self.discrete {Interpolation::Hold}else{a.interpolation} {
                Interpolation::Hold=>a.value,
                Interpolation::Linear=>a.value+(b.value-a.value)*x/dt,
                Interpolation::Bezier=>{
                    let t=solve_monotonic(x as f64,[0.,a.outgoing[0].clamp(0.,dt) as f64,(dt+b.incoming[0]).clamp(0.,dt) as f64,dt as f64]);
                    bez(t,[a.value as f64,(a.value+a.outgoing[1]) as f64,(b.value+b.incoming[1]) as f64,b.value as f64]) as f32
                }
            });
        }
        let slope=if !self.discrete && self.post==PostExtrapolation::Slope {
            self.keys.range(..start).next_back().map_or(0.,|(&prev,p)|match p.interpolation {
                Interpolation::Hold=>0.,Interpolation::Linear=>(a.value-p.value)/(start.get()-prev.get()),
                Interpolation::Bezier=>if a.incoming[0].abs()>1e-6 {a.incoming[1]/a.incoming[0]}else{0.}
            })
        }else{0.};
        Some(a.value+(frame.get()-start.get())*if slope.is_finite(){slope}else{0.})
    }
}

/// Explicit key command for an animatable property control.
pub fn set_key_menu(response: &egui::Response, motion: bool) -> bool {
    let mut requested=false;
    if motion && response.enabled() {
        response.context_menu(|ui| {
            if ui.button("Set Key").clicked() { requested=true; ui.close(); }
        });
    }
    requested
}
/// Record one value at the requested time without synthesizing a first key.
pub fn set_property_key(curve: &mut ScalarCurve, frame:u32, value:f32, discrete:bool) {
    if !value.is_finite() {return}
    curve.discrete=discrete;
    let key=curve.keys.entry(frame).or_insert_with(||ScalarKey::new(value));
    key.value=value;
    if discrete {key.interpolation=Interpolation::Hold;}
}

/// Shared property indication, independent of application-specific curve types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum PropertyState { #[default] Constant, Extrapolated, Interpolated, Key }
impl PropertyState {
    pub fn from_times(motion:bool, time:f32, times:impl IntoIterator<Item=f32>)->Self {
        if !motion || !time.is_finite(){return Self::Constant;}
        let mut lo=f32::INFINITY; let mut hi=f32::NEG_INFINITY;
        for t in times {if t==time{return Self::Key;} lo=lo.min(t);hi=hi.max(t);}
        if lo>hi {Self::Constant} else if time<lo || time>hi {Self::Extrapolated} else {Self::Interpolated}
    }
    pub fn color(self)->Option<egui::Color32>{
        let rgb=match self {Self::Constant=>return None,Self::Key=>[40,86,56],Self::Interpolated=>[101,85,29],Self::Extrapolated=>[80,52,99]};
        Some(egui::Color32::from_rgb(rgb[0],rgb[1],rgb[2]))
    }
}
impl ScalarCurve {
    pub fn property_state(&self,motion:bool,time:f32)->PropertyState {
        PropertyState::from_times(motion,time,self.keys.times().map(|t|t.get()))
    }
}
/// Apply the shared background to a numeric, boolean or color property widget.
pub fn property_widget<R>(ui:&mut egui::Ui,state:PropertyState,draw:impl FnOnce(&mut egui::Ui)->R)->R {
    // Keep the same widget identity as the playhead crosses a key.
    ui.scope(|ui|{
        if let Some(color)=state.color(){
            let visuals=ui.visuals_mut();
            visuals.extreme_bg_color=color;
            let w=&mut visuals.widgets;
            for v in [&mut w.inactive,&mut w.hovered,&mut w.active,&mut w.open]{
                v.bg_fill=color;
                v.weak_bg_fill=color;
            }
        }
        draw(ui)
    }).inner
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PropertyAction { SetKey, RemoveCurve }
impl PropertyAction {
    pub fn apply(self,curve:&mut ScalarCurve,frame:u32,value:f32,discrete:bool){
        match self {
            Self::SetKey=>set_property_key(curve,frame,value,discrete),
            Self::RemoveCurve if !curve.keys.is_empty()=>{
                let constant=curve.sample(frame).unwrap_or(value);
                *curve=ScalarCurve{constant:Some(constant),discrete:curve.discrete,..Default::default()};
            }
            Self::RemoveCurve=>{}
        }
    }
}

pub fn channel_control(ui:&mut egui::Ui,state:PropertyState,writable:bool,
    draw:impl FnOnce(&mut egui::Ui)->egui::Response)->(egui::Response,Option<PropertyAction>){
    let response=property_widget(ui,state,draw);
    if let Some(color)=state.color(){
        ui.painter().rect_stroke(response.rect.expand(1.),3.,egui::Stroke::new(2.,color),egui::StrokeKind::Outside);
    }
    let mut requested=None;
    if writable && response.enabled(){
        response.context_menu(|ui|{
            if ui.button("Set Key").clicked(){requested=Some(PropertyAction::SetKey);ui.close();}
            if state!=PropertyState::Constant && ui.button("Remove Curve").on_hover_text("Keep the value at the current frame").clicked(){
                requested=Some(PropertyAction::RemoveCurve);ui.close();
            }
        });
    }
    (response,requested)
}

/// Application-wide UI preference, independent of the document and undo.
pub fn auto_key(ctx:&egui::Context)->bool {
    ctx.data(|d|d.get_temp::<bool>(egui::Id::unique("scenic.auto_key"))).unwrap_or(true)
}
pub fn auto_key_button(ui:&mut egui::Ui){
    let enabled=auto_key(ui.ctx());
    if crate::icons::button(ui,"auto-key",if enabled{"Auto Key · On"}else{"Auto Key · Off"},enabled){
        ui.ctx().data_mut(|d|d.insert_temp(egui::Id::unique("scenic.auto_key"),!enabled));
    }
}

/// Without Auto Key, edit the preceding key (including an exact match),
/// or the first key when the current time precedes the entire curve.
/// A channel without keys remains constant.
pub fn record_scalar(curve:&mut ScalarCurve,frame:u32,previous:f32,value:f32,discrete:bool,auto:bool){
    if previous==value || !value.is_finite(){return}
    let time=Time::from(frame);
    let exists=curve.keys.contains_key(&time);
    if !auto {
        let target=curve.keys.range(..=time).next_back().or_else(||curve.keys.first_key_value()).map(|(&t,_)|t);
        curve.discrete=discrete;
        if let Some(t)=target {
            if let Some(key)=curve.keys.get_mut(&t){
                key.value=value;
                if discrete {key.interpolation=Interpolation::Hold;}
            }
            if discrete {curve.post=PostExtrapolation::Hold;}
        }else{curve.constant=Some(value);}
        return
    }
    set_property_key(curve,frame,value,discrete);
    if discrete {curve.post=PostExtrapolation::Hold;}
    else if !exists && let Some(key)=curve.keys.get_mut(&time){
        key.interpolation=Interpolation::Bezier;
    }
}

#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Recording { Static, Classic, Motion }
impl<D:Clone> crate::Layer<D>{
    pub fn recording(&self,frame:u32)->Recording{
        match self.held(frame){
            Some(k) if k.tween && k.motion.is_some()=>Recording::Motion,
            Some(k) if k.tween=>Recording::Classic,
            _=>Recording::Static,
        }
    }
    /// The caller provides the evaluated frame, including unchanged properties.
    pub fn record_frame(&mut self,frame:u32,data:D,auto:bool){
        if self.locked{return}
        let Some((&start,key))=self.keys.range(..=frame).next_back() else{return};
        let dest=if auto && self.recording(frame)==Recording::Classic {frame}else{start};
        let mut key=key.clone();
        key.data=data;
        self.keys.insert(dest,key);
    }
}

/// Primary click edits the color; secondary click is reserved for channel_control.
pub fn channel_color(ui:&mut egui::Ui,rgb:&mut [u8;3])->egui::Response {
    let color=egui::Color32::from_rgb(rgb[0],rgb[1],rgb[2]);
    let mut response=ui.add(egui::Button::new("").fill(color).min_size(egui::vec2(24.,20.)));
    let id=response.id.with("channel_color_inline");
    let mut open=ui.ctx().data(|d|d.get_temp::<bool>(id)).unwrap_or(false);
    if response.clicked_by(egui::PointerButton::Primary){open=!open;}
    if open && response.enabled(){
        let mut edited=color;
        // Render in the same UI, without a competing window or popup.
        ui.vertical(|ui|{
            egui::color_picker::color_picker_color32(ui,&mut edited,egui::color_picker::Alpha::Opaque);
            if ui.button("Close").clicked(){open=false;}
        });
        let next=[edited.r(),edited.g(),edited.b()];
        if next!=*rgb{*rgb=next;response.mark_changed();}
    }else if !response.enabled(){open=false;}
    ui.ctx().data_mut(|d|d.insert_temp(id,open));
    response
}

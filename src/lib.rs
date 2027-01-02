//! Shared scene editor widgets. Application data lives in generic layer keys.
pub use egui;
pub use scenic;
pub mod scenic_io;
use egui::{Color32 as C, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use theme::T;
use serde::{Serialize,Deserialize};
use std::collections::BTreeMap;

pub mod theme;
pub mod motion;
pub mod numeric_drag;
pub mod icons;
pub mod motion_editor;
pub mod regions;
mod shell;
pub use shell::*;
pub const REVISION:&str=include_str!("../REVISION");
const ACCENT:C=C::from_rgb(72,221,190);

#[derive(Clone,Serialize,Deserialize)]
pub struct Document<D> {
    pub title:String,
    pub size:[u32;2],
    pub fps:Option<f64>,
    pub scenes:Vec<Scene<D>>,
    #[serde(skip)]
    pub scenic_source:Option<scenic::Document>,
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Scene<D> {
    #[serde(default)] pub regions:Vec<regions::TimingRegion>,
    pub name:String,
    pub frames:u32,
    pub layers:Vec<Layer<D>>,
    #[serde(skip)]
    pub scenic_source:Option<scenic::Prim>,
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Layer<D> {
    pub name:String,
    pub visible:bool,
    pub locked:bool,
    #[serde(default)]
    pub header_color:Option<[u8;3]>,
    pub keys:BTreeMap<u32,Key<D>>,
    pub animation:Animation,
    #[serde(skip)]
    pub scenic_source:Option<scenic::Prim>,
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Key<D> {
    pub data:D,
    pub tween:bool,
    pub motion:Option<motion::MotionCurve>,
    pub motion_channels:BTreeMap<String,motion::MotionCurve>,
}
#[derive(Clone,Default,Serialize,Deserialize)]
pub struct Animation {
    pub defaults:BTreeMap<String,f32>,
    pub scalar_channels:BTreeMap<String,motion::ScalarCurve>,
}
impl Animation {
    pub fn sample(&self,name:&str,f:u32)->Option<f32>{
        self.scalar_channels.get(name).and_then(|c|c.sample(f)).or_else(||self.defaults.get(name).copied())
    }
    pub fn register(&mut self,name:&str,base:f32,discrete:bool){
        self.defaults.insert(name.into(),base);
        if self.scalar_channels.get(name).is_some_and(|c|c.keys.is_empty()){
            if let Some(v)=self.scalar_channels.remove(name).and_then(|c|c.constant){self.defaults.insert(name.into(),v);}
        }else if let Some(c)=self.scalar_channels.get_mut(name){c.discrete=discrete;}
    }
    pub fn prune_empty_channels(&mut self){
        let defaults=&mut self.defaults;
        self.scalar_channels.retain(|path,c|{
            if !c.keys.is_empty(){return true;}
            if let Some(value)=c.constant {defaults.insert(path.clone(),value);}
            false
        });
    }
}
impl<D> Key<D>{
    pub fn new(data:D)->Self{Self{data,tween:true,motion:Some(motion::MotionCurve::default()),motion_channels:BTreeMap::new()}}
}
impl<D> Layer<D>{
    pub fn new(name:impl Into<String>,data:D)->Self{
        Self{name:name.into(),visible:true,locked:false,header_color:None,keys:BTreeMap::from([(1,Key::new(data))]),animation:Animation::default(),scenic_source:None}
    }
    pub fn held(&self,f:u32)->Option<&Key<D>>{self.keys.range(..=f).next_back().map(|(_,k)|k)}
    pub fn span(&self,f:u32,channel:&str)->Option<(&D,&D,f32)>{
        let (&a,k)=self.keys.range(..=f).next_back()?;
        let (&b,next)=self.keys.range(a.checked_add(1)?..).next()?;
        let t=(f-a) as f32/(b-a) as f32;
        let curve=k.motion_channels.get(channel).copied().or(k.motion);
        Some((&k.data,&next.data,if k.tween{curve.map_or(t,|c|c.sample(t))}else{0.}))
    }
}
impl<D> Scene<D>{
    pub fn new(name:impl Into<String>,data:D)->Self{Self{name:name.into(),frames:120,regions:vec![],layers:vec![Layer::new("Layer_1",data)],scenic_source:None}}
}
impl<D> Document<D>{
    pub fn new(title:impl Into<String>,size:[u32;2],fps:Option<f64>,data:D)->Self{
        Self{title:title.into(),size,fps,scenes:vec![Scene::new("Scene_1",data)],scenic_source:None}
    }
}

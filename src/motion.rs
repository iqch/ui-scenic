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
#[derive(Clone,Debug,Default,PartialEq,Serialize,Deserialize)]
pub struct ScalarCurve {
    pub keys:std::collections::BTreeMap<u32,ScalarKey>,
    #[serde(default)] pub discrete:bool,
    #[serde(default)] pub pre:PostExtrapolation,
    #[serde(default)] pub post:PostExtrapolation,
}
#[derive(Clone,Copy,Debug,PartialEq,Serialize,Deserialize)]
pub struct ScalarKey {
    pub value:f32,
    #[serde(default)] pub interpolation:Interpolation,
    /// Handle offsets in frames and native value units.
    pub incoming:[f32;2],
    pub outgoing:[f32;2],
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Serialize,Deserialize)]
pub enum Interpolation {Hold,#[default] Linear,Bezier}
impl ScalarKey {pub fn new(value:f32)->Self {Self{value,interpolation:Interpolation::Linear,incoming:[-1.,0.],outgoing:[1.,0.]}}}
impl ScalarCurve {
    pub fn sample(&self,frame:u32)->Option<f32> {
        let (&first,initial)=self.keys.first_key_value()?;
        if frame<=first {
            let slope=if !self.discrete && self.pre==PostExtrapolation::Slope {
                self.keys.iter().nth(1).map_or(0.,|(&next,b)|match initial.interpolation {
                    Interpolation::Hold=>0.,
                    Interpolation::Linear=>(b.value-initial.value)/(next-first) as f32,
                    Interpolation::Bezier=>if initial.outgoing[0].abs()>1e-6 {initial.outgoing[1]/initial.outgoing[0]}else{0.}
                })
            }else{0.};
            return Some(initial.value-(first-frame) as f32*if slope.is_finite(){slope}else{0.})
        }
        let (&start,a)=self.keys.range(..=frame).next_back()?;
        if frame==start{return Some(a.value);}
        if let Some((&end,b))=self.keys.range((std::ops::Bound::Excluded(start),std::ops::Bound::Unbounded)).next(){
            let dt=(end-start) as f32;let x=(frame-start) as f32;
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
                Interpolation::Hold=>0.,Interpolation::Linear=>(a.value-p.value)/(start-prev) as f32,
                Interpolation::Bezier=>if a.incoming[0].abs()>1e-6 {a.incoming[1]/a.incoming[0]}else{0.}
            })
        }else{0.};
        Some(a.value+(frame-start) as f32*if slope.is_finite(){slope}else{0.})
    }
}

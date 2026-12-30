use super::*;
use crate::motion::{MotionCurve,PostExtrapolation};
pub fn mode(ui:&mut Ui,tween:&mut bool,motion:&mut Option<MotionCurve>){
    let mut mode=if !*tween{0}else if motion.is_some(){2}else{1};
    let old=mode;
    egui::ComboBox::from_id_salt("tween").selected_text(["No tween","Classic tween","Motion tween"][mode]).show_ui(ui,|ui|{
        for (i,name) in ["No tween","Classic tween","Motion tween"].iter().enumerate(){ui.selectable_value(&mut mode,i,*name);}
    });
    if mode!=old {*tween=mode!=0;*motion=if mode==2{Some(MotionCurve::default())}else{None};}
}
pub fn show<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32){
    editor(ui,layer,frame,frames,None);
}

pub type ChannelChoices=std::collections::BTreeMap<String,Vec<(u64,String)>>;

/// Use the same graph and property list, with keys authored by value changes.
pub fn show_channels<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32,choices:&ChannelChoices){
    editor(ui,layer,frame,frames,Some(choices));
}

fn editor<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32,choices:Option<&ChannelChoices>){
        let changes_only=choices.is_some();
        let f=*frame;
        let locked=layer.locked;
        let l=&mut layer.animation;
        let independent_id=ui.scope_id().with("independent_mode");
        let mut independent=changes_only || ui.data_mut(|d|d.get_temp::<bool>(independent_id)).unwrap_or(true);
        let mut hidden=Vec::<String>::new();
        let filter_id=ui.scope_id().with("channel_filter");
        let mut values=Vec::<(String,f32)>::new();
        ui.horizontal(|ui|{
            if !changes_only {ui.selectable_value(&mut independent,true,"Channels");
            ui.selectable_value(&mut independent,false,"Span easing");}
            ui.separator();ui.strong(&layer.name);ui.label(format!("Frame {f}"));
        if independent {
            let mut catalog=l.defaults.clone();
            for (name,c) in &l.scalar_channels {catalog.entry(name.clone()).or_insert_with(||c.sample(f).unwrap_or(0.));}
            values=catalog.into_iter().collect();
            hidden=ui.data(|d|d.get_temp::<Vec<String>>(filter_id)).unwrap_or_default();
            let mut query=ui.data(|d|d.get_temp::<String>(filter_id.with("query"))).unwrap_or_default();
            let count=values.iter().filter(|(n,_)|!hidden.contains(n)).count();
            ui.menu_button(format!("Channels {}/{}",count,values.len()),|ui|{
                ui.horizontal(|ui|{
                    if ui.button("All").clicked(){hidden.clear();}
                    if ui.button("None").clicked(){hidden=values.iter().map(|(n,_)|n.clone()).collect();}
                    if ui.button("Keyed").clicked(){hidden=values.iter().filter(|(n,_)|!l.scalar_channels.get(n).is_some_and(|c|!c.keys.is_empty())).map(|(n,_)|n.clone()).collect();}
                });
                ui.add(egui::TextEdit::singleline(&mut query).hint_text("Find channel"));
                ui.separator();
                let needle=query.to_lowercase();
                egui::ScrollArea::vertical().max_height(300.).show(ui,|ui|{
                    for (name,_) in &values {
                        if !name.to_lowercase().contains(&needle) && !channel_label(name).to_lowercase().contains(&needle){continue;}
                        let mut on=!hidden.contains(name);
                        if ui.checkbox(&mut on,channel_label(name)).changed(){if on{hidden.retain(|n|n!=name);}else{hidden.push(name.clone());}}
                    }
                });
            });
            ui.data_mut(|d|{d.insert_temp(filter_id,hidden.clone());d.insert_temp(filter_id.with("query"),query);});
        }
        });
        if !changes_only {ui.data_mut(|d|d.insert_temp(independent_id,independent));}
        if independent {
            let values:Vec<_>=values.into_iter().filter(|(n,_)|!hidden.contains(n)).collect();
            let id=filter_id.with("scalar_channel");
            let mut selected=ui.data_mut(|d|d.get_temp::<String>(id)).unwrap_or_default();
            if !values.iter().any(|(k,_)|*k==selected){selected=values.first().map(|(k,_)|k.clone()).unwrap_or_default();}
            // AC dock layout: property list at left, graph at right, fixed header.
            let body=ui.available_rect_before_wrap();
            let list_w=310.0_f32.min(body.width()*0.45);
            let left=Rect::from_min_max(body.min,pos2(body.left()+list_w,body.bottom()));
            let right=Rect::from_min_max(pos2(left.right()+6.,body.top()),body.max);
            {let mut child=ui.new_child(egui::UiBuilder::new().id_salt("channel_list_pane").max_rect(left));let ui=&mut child;
                ui.set_clip_rect(left.intersect(ui.clip_rect()));
                ui.horizontal(|ui|{ui.strong("Property");ui.add_space((list_w-185.).max(0.));ui.label("Value     Key");});
                ui.separator();
                egui::ScrollArea::vertical().id_salt("channel_list").max_height(ui.available_height().max(0.)).show(ui,|ui|{
                    for (index,(name,base)) in values.iter().enumerate() {ui.push_id(name,|ui|{ui.horizontal(|ui|{
                        let active=selected==*name;
                        let keyed=l.scalar_channels.get(name).is_some_and(|c|c.keys.contains_key(&f));
                        let mut value=l.scalar_channels.get(name).and_then(|c|c.sample(f)).unwrap_or(*base);
                        let color=curve_color(index);
                        let (box_rect,label)=ui.allocate_exact_size(vec2((list_w-137.).max(42.),22.),Sense::click());
                        let paint=ui.painter_at(box_rect);
                        if active || label.hovered(){paint.rect_filled(box_rect,2.,if active{T.active}else{T.hover});}
                        paint.circle_filled(box_rect.left_center()+vec2(6.,0.),3.,color);
                        paint.text(box_rect.left_center()+vec2(15.,0.),egui::Align2::LEFT_CENTER,channel_label(name),egui::FontId::proportional(12.),if keyed{ACCENT}else{T.text});
                        if label.clicked(){selected=name.clone();ui.data_mut(|d|d.remove::<Picks>(id.with("keys")));}
                        label.on_hover_text(channel_label(name));
                        let discrete=l.scalar_channels.get(name).is_some_and(|c|c.discrete);
                        ui.add_enabled_ui(!locked,|ui|{
                            let old=value;
                            if let Some(items)=choices.and_then(|all|all.get(name)){
                                let label=items.iter().find(|(v,_)|*v as f32==value).map_or("Missing",|(_,label)|label.as_str());
                                egui::ComboBox::from_id_salt("choice").width(65.).selected_text(label).show_ui(ui,|ui|{
                                    for (v,label) in items{ui.selectable_value(&mut value,*v as f32,label.as_str());}
                                });
                            }else if discrete{let mut on=value>=0.5;if ui.checkbox(&mut on,"").changed(){value=if on{1.}else{0.};}}else{ui.add_sized([65.,20.],crate::numeric_drag::DragValue::new(&mut value).speed(0.01));}
                            let toggle=(!changes_only || keyed) && crate::icons::button(ui,if keyed{"channel-key-on"}else{"channel-key-off"},if keyed{"Remove channel key"}else{"Insert channel key"},keyed);
                            if toggle||value!=old {selected=name.clone();ui.data_mut(|d|d.remove::<Picks>(id.with("keys")));let c=l.scalar_channels.entry(name.clone()).or_default();c.discrete=discrete;if toggle&&keyed&&value==old{c.keys.remove(&f);}else{let k=c.keys.entry(f).or_insert_with(||{let mut k=crate::motion::ScalarKey::new(value);k.interpolation=crate::motion::Interpolation::Bezier;k});k.value=value;if discrete{k.interpolation=crate::motion::Interpolation::Hold;c.post=PostExtrapolation::Hold;}}}
                        });
                    });});}
                });
            }
            let mut child=ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(right));
            child.set_clip_rect(right.intersect(ui.clip_rect()));
            graph(&mut child,id,l,&values,&mut selected,frame,frames,locked,choices);
            ui.data_mut(|d|d.insert_temp(id,selected));
            return;
        }
        let channels:Vec<_>=l.defaults.keys().map(|n|(n.clone(),channel_label(n))).collect();
        let span={
            let end=layer.keys.last_key_value().map(|(&n,_)|n).unwrap_or(f);
            let at=if f>=end && layer.keys.len()>1 {end-1}else{f};
            layer.keys.range_mut(..=at).next_back().map(|(&n,k)|{
                (n,&mut k.tween,&mut k.motion,&mut k.motion_channels)
            })
        };
        let Some((start,tween,motion,overrides))=span else{return};
        ui.add_enabled_ui(!locked,|ui|{
            ui.horizontal(|ui|{ui.label(format!("Span from frame {start}"));mode(ui,tween,motion);});
            let Some(base)=motion.as_mut().filter(|_|*tween) else{ui.label("Select Motion tween to edit its easing curve.");return};
            let id=ui.scope_id().with("motion_channel");
            let mut selected=ui.data_mut(|d|d.get_temp::<String>(id)).unwrap_or_default();
            if !channels.iter().any(|(k,_)|*k==selected){selected.clear();}
            egui::ComboBox::from_id_salt("channel").selected_text(channels.iter().find(|(k,_)|*k==selected).map(|(_,v)|v.as_str()).unwrap_or("Default easing")).show_ui(ui,|ui|{
                ui.selectable_value(&mut selected,String::new(),"Default easing");
                for (k,v) in &channels {ui.selectable_value(&mut selected,k.clone(),v);}
            });
            ui.data_mut(|d|d.insert_temp(id,selected.clone()));
            let mut local=overrides.get(&selected).copied().unwrap_or_else(||{let mut c=*base;c.1=PostExtrapolation::Hold;c});
            let before=local;
            let curve=if selected.is_empty(){base}else{&mut local};
            ui.horizontal(|ui|{
                if ui.button("Linear").clicked(){curve.0=MotionCurve::default().0;}
                if ui.button("Ease in/out").clicked(){curve.0=[0.42,0.,0.58,1.];}
                for (i,v) in curve.0.iter_mut().enumerate(){ui.add(egui::DragValue::new(v).speed(0.01).range(0.0..=1.0).prefix(["X1 ","Y1 ","X2 ","Y2 "][i]));}
            });
            if !selected.is_empty() {egui::ComboBox::from_id_salt("post_extrapolation").selected_text(match curve.1 {PostExtrapolation::Hold=>"Hold",PostExtrapolation::Slope=>"Slope"}).show_ui(ui,|ui|{
                ui.selectable_value(&mut curve.1,PostExtrapolation::Hold,"Hold");
                ui.selectable_value(&mut curve.1,PostExtrapolation::Slope,"Slope");
            }).response.on_hover_text("Post extrapolation after the final key; set on its incoming Motion tween span.");
            ui.label("Post extrapolation (after final key)");}
            let (rect,response)=ui.allocate_exact_size(vec2(ui.available_width().max(1.),ui.available_height().max(40.)),Sense::hover());
            let r=rect.shrink(14.);let painter=ui.painter_at(rect);
            let point=|x:f32,y:f32|pos2(r.left()+x*r.width(),r.bottom()-y*r.height());
            for i in 0..=4 {let t=i as f32/4.;painter.line_segment([point(t,0.),point(t,1.)],Stroke::new(1.,T.separator));painter.line_segment([point(0.,t),point(1.,t)],Stroke::new(1.,T.separator));}
            for i in 0..2 {let j=i*2;let h=point(curve.0[j],curve.0[j+1]);let hit=Rect::from_center_size(h,vec2(18.,18.));let drag=ui.interact(hit,response.id.with(i),Sense::drag());if drag.dragged() && let Some(p)=drag.interact_pointer_pos(){curve.0[j]=((p.x-r.left())/r.width()).clamp(0.,1.);curve.0[j+1]=((r.bottom()-p.y)/r.height()).clamp(0.,1.);}let h=point(curve.0[j],curve.0[j+1]);let end=if i==0{point(0.,0.)}else{point(1.,1.)};painter.line_segment([end,h],Stroke::new(1.,C::GRAY));painter.circle_filled(h,5.,C::YELLOW);}
            let points=(0..=128).map(|i|{let t=i as f32/128.;point(t,curve.sample(t))}).collect();painter.add(egui::Shape::line(points,Stroke::new(2.,C::LIGHT_BLUE)));
            if !selected.is_empty() && local!=before {overrides.insert(selected,local);}
        });
    }

// Graph layout and grid/diamond primitives adapted from AC Motion Editor.
fn nice_step(span:f32)->f32 {
    let raw=(span/4.0).max(1e-3);let p=10f32.powf(raw.log10().floor());
    [1.0,2.0,5.0,10.0].into_iter().map(|m|m*p).find(|s|*s>=raw).unwrap_or(10.0*p)
}
fn diamond(p:&egui::Painter,c:Pos2,r:f32,fill:C,stroke:Stroke){
    p.add(egui::Shape::convex_polygon(vec![c+vec2(0.,-r),c+vec2(r,0.),c+vec2(0.,r),c+vec2(-r,0.)],fill,stroke));
}
fn channel_label(name:&str)->String {
    name.replace('/'," / ")
}

use crate::motion::{Interpolation,ScalarKey};
type Picks=Vec<(String,u32)>;
type Clip=Vec<(String,u32,ScalarKey)>;
fn curve_color(i:usize)->C{
    let colors=[ACCENT,C::LIGHT_BLUE,C::LIGHT_RED,C::KHAKI,C::from_rgb(210,155,250),C::LIGHT_GREEN];
    colors[i%colors.len()]
}
fn snapshot(l:&Animation,keys:&Picks)->Clip{
    keys.iter().filter_map(|(n,f)|Some((n.clone(),*f,*l.scalar_channels.get(n)?.keys.get(f)?))).collect()
}
fn remove(l:&mut Animation,keys:&Picks){
    for (n,f) in keys {if let Some(c)=l.scalar_channels.get_mut(n){c.keys.remove(f);}}
}
// Move atomically. An unselected neighbour cannot be overwritten or crossed.
fn retime(l:&mut Animation,keys:&mut Picks,source:&Clip,dx:i64,dy:f32,last:u32)->i64{
    let (mut low,mut high)=(i64::MIN,i64::MAX);
    for (n,f,_) in source {
        low=low.max(1-*f as i64);high=high.min(last as i64-*f as i64);
        if let Some(c)=l.scalar_channels.get(n){
            for &t in c.keys.keys(){
                if keys.iter().any(|(a,b)|a==n && *b==t){continue}
                let d=t as i64-*f as i64;
                if d<0{low=low.max(d+1)}else{high=high.min(d-1)}
            }
        }
    }
    if low>high || source.is_empty(){return 0}
    let shift=dx.clamp(low,high);
    remove(l,keys);keys.clear();
    for (n,f,k) in source{
        let t=(*f as i64+shift) as u32;
        let mut key=*k;
        let c=l.scalar_channels.entry(n.clone()).or_default();
        if !c.discrete && (key.value+dy).is_finite(){key.value+=dy;}
        c.keys.insert(t,key);keys.push((n.clone(),t));
    }
    shift
}
#[derive(Clone)]
struct Drag {
    from:Pos2, kind:u8, key:(String,u32), source:Clip, old:Picks, range:[f32;2],
}
fn graph(ui:&mut Ui,id:egui::Id,l:&mut Animation,values:&[(String,f32)],selected:&mut String,frame:&mut u32,frames:u32,locked:bool,choices:Option<&ChannelChoices>){
    if values.is_empty(){ui.label("Choose channels in the filter.");return}
    let kid=id.with("keys");
    let mut keys=ui.data(|d|d.get_temp::<Picks>(kid)).unwrap_or_default();
    keys.retain(|(n,f)|values.iter().any(|(name,_)|name==n)&&l.scalar_channels.get(n).is_some_and(|c|c.keys.contains_key(f)));
    let mut drag=ui.data(|d|d.get_temp::<Drag>(id.with("drag")));
    let mut linked=ui.data(|d|d.get_temp::<bool>(id.with("linked"))).unwrap_or(true);
    let mut solo=ui.data(|d|d.get_temp::<bool>(id.with("solo"))).unwrap_or(false);
    let mut zoom=ui.data(|d|d.get_temp::<f32>(id.with("zoom"))).unwrap_or(1.);
    let mut pan=ui.data(|d|d.get_temp::<f32>(id.with("pan"))).unwrap_or(0.);
    let mut action=0;
    let clip_id=egui::Id::unique("scenic_motion_clipboard");
    ui.horizontal_wrapped(|ui|{
        ui.checkbox(&mut solo,"Solo");
        ui.checkbox(&mut linked,"Link handles");
        for (i,label) in ["Copy","Cut","Paste","Delete"].iter().enumerate(){
            if ui.add_enabled((!locked||i==0)&&(!keys.is_empty()||i==2),egui::Button::new(*label)).clicked(){action=i+1;}
        }
        if ui.button("Fit").clicked(){zoom=1.;pan=0.;}
        ui.add(egui::Slider::new(&mut zoom,1.0..=32.).show_value(false).text("Zoom"));
        if zoom>1.{ui.add(egui::Slider::new(&mut pan,0.0..=1.).show_value(false).text("Pan"));}
    });
    if solo {keys.retain(|(n,_)|n.as_str()==selected.as_str());}
    let active=if keys.is_empty(){vec![(selected.clone(),*frame)]}else{keys.clone()};
    let channels:std::collections::BTreeSet<_>=active.iter().map(|(n,_)|n.clone()).collect();
    ui.add_enabled_ui(!locked,|ui|{ui.horizontal_wrapped(|ui|{
        for pre in [true,false]{
            let mode=|name:&str|l.scalar_channels.get(name).map_or(PostExtrapolation::Hold,|c|if pre{c.pre}else{c.post});
            let current=mode(channels.iter().next().map(String::as_str).unwrap_or(selected));
            let mixed=channels.iter().any(|n|mode(n)!=current);
            let mut set=None;
            let title=if pre{"Pre"}else{"Post"};
            ui.add_enabled_ui(channels.iter().any(|n|!l.scalar_channels.get(n).is_some_and(|c|c.discrete)),|ui|{
                egui::ComboBox::from_id_salt(title).width(100.).selected_text(if mixed{format!("{title} · mixed")}else{format!("{title} · {current:?}")}).show_ui(ui,|ui|{
                    for m in [PostExtrapolation::Hold,PostExtrapolation::Slope]{if ui.selectable_label(!mixed&&current==m,format!("{m:?}")).clicked(){set=Some(m);ui.close();}}
                });
            });
            if let Some(m)=set {for n in &channels{if !l.scalar_channels.get(n).is_some_and(|c|c.discrete){let c=l.scalar_channels.entry(n.clone()).or_default();if pre{c.pre=m}else{c.post=m}}}}
        }
        ui.separator();
        let mut same=ui.data(|d|d.get_temp::<bool>(id.with("same"))).unwrap_or(false);
        if ui.checkbox(&mut same,"Same for all").changed(){ui.data_mut(|d|d.insert_temp(id.with("same"),same));}
        let mut targets=active.clone();
        if same {
            let times:std::collections::BTreeSet<_>=active.iter().map(|k|k.1).collect();
            targets.clear();
            for (name,_) in values {
                if solo && name.as_str()!=selected.as_str(){continue}
                if let Some(c)=l.scalar_channels.get(name){
                    for &f in &times{if c.keys.contains_key(&f){targets.push((name.clone(),f));}}
                }
            }
        }
        for m in [Interpolation::Hold,Interpolation::Linear,Interpolation::Bezier]{
            let on=targets.iter().all(|(n,f)|l.scalar_channels.get(n).and_then(|c|c.keys.get(f)).is_some_and(|k|k.interpolation==m));
            if ui.selectable_label(on,format!("{m:?}")).clicked(){
                for (n,f) in &targets{if let Some(c)=l.scalar_channels.get_mut(n).filter(|c|!c.discrete){
                    if let Some(k)=c.keys.get_mut(f){k.interpolation=m;}
                }}
            }
        }
        ui.menu_button("Ease",|ui|{
            for (label,left,right) in [("Ease in",0.,1.),("Ease out",1.,0.),("Smooth",0.,0.)]{
                if ui.button(label).clicked(){
                    for (n,f) in &targets{
                        let Some(c)=l.scalar_channels.get_mut(n).filter(|c|!c.discrete) else{continue};
                        let Some((&end,b))=c.keys.range(f.saturating_add(1)..).next() else{continue};
                        let end_value=b.value;
                        let Some(a)=c.keys.get_mut(f) else{continue};
                        let dx=(end-*f) as f32/3.;
                        let dy=(end_value-a.value)/3.;
                        a.interpolation=Interpolation::Bezier;
                        a.outgoing=[dx,left*dy];
                        if let Some(b)=c.keys.get_mut(&end){b.incoming=[-dx,-right*dy];}
                    }
                    ui.close();
                }
            }
        });
        ui.label(format!("{} keys",keys.len()));
    });});
    let span=((frames-1) as f32/zoom).max(1.);
    let start=1.+((frames-1) as f32-span).max(0.)*pan;
    let end=start+span;
    let mut lo=f32::INFINITY;let mut hi=f32::NEG_INFINITY;
    for (n,v) in values{
        if solo && n.as_str()!=selected.as_str(){continue}
        if let Some(c)=l.scalar_channels.get(n){
            for k in c.keys.values(){lo=lo.min(k.value);hi=hi.max(k.value);}
            for i in 0..=96 {if let Some(y)=c.sample((start+span*i as f32/96.).round() as u32){lo=lo.min(y);hi=hi.max(y);}}
        }
        if n.as_str()==selected.as_str(){lo=lo.min(*v);hi=hi.max(*v);}
    }
    let pad=((hi-lo)*0.13).max(0.1);lo-=pad;hi+=pad;
    if let Some(d)=&drag{[lo,hi]=d.range;}
    let (rect,res)=ui.allocate_exact_size(ui.available_size().max(vec2(1.,1.)),Sense::click_and_drag());
    if rect.width()<120.||rect.height()<75.{return}
    let r=Rect::from_min_max(rect.min+vec2(54.,42.),rect.max-vec2(10.,8.));
    let p=ui.painter_at(rect);p.rect_filled(rect,0.,T.panel_alt);
    let lane=r.top()-8.;
    p.rect_filled(Rect::from_min_max(rect.min,pos2(rect.right(),r.top())),0.,T.header);
    let pt=|f:f32,y:f32|pos2(r.left()+(f-start)*r.width()/span,r.bottom()-(y-lo)*r.height()/(hi-lo));
    let time=|x:f32|(start+(x-r.left())*span/r.width()).round().clamp(1.,frames as f32) as u32;
    let val=|y:f32|lo+(r.bottom()-y)*(hi-lo)/r.height();
    let text=|q,a,s:String|{p.text(q,a,s,egui::FontId::monospace(11.),T.text_dim);};
    text(pos2(rect.left()+5.,lane),egui::Align2::LEFT_CENTER,"All".into());
    let step=nice_step(hi-lo);
    for i in 0..16{let y=((lo/step).ceil()+i as f32)*step;if y>hi{break}
        let q=pt(start,y);p.line_segment([q,pt(end,y)],Stroke::new(1.,if y.abs()<1e-6{T.control_edge}else{T.separator}));
        text(q-vec2(5.,0.),egui::Align2::RIGHT_CENTER,format!("{y:.2}"));
    }
    let cell=r.width()/span;
    let stride=if cell<8.{10u32}else{5u32};
    let ruler=p.with_clip_rect(p.clip_rect().intersect(Rect::from_min_max(pos2(r.left(),rect.top()),pos2(r.right(),r.bottom()))));
    let first=start.ceil() as u32;
    let last=end.floor().min(frames as f32) as u32;
    let tick_top=rect.top()+24.;
    for f in (first..=last).filter(|f|*f==1||*f%stride==0){
        let q=pt(f as f32,hi);
        p.line_segment([q,pt(f as f32,lo)],Stroke::new(1.,T.separator));
        ruler.text(pos2(q.x,tick_top-12.),egui::Align2::CENTER_CENTER,f.to_string(),crate::theme::font(crate::theme::Type::Caption),T.text_dim);
        ruler.vline(q.x,tick_top-4. ..=tick_top,Stroke::new(1.,T.text_dim));
    }
    let gp=p.with_clip_rect(r.intersect(ui.clip_rect()));
    let pointer=res.interact_pointer_pos().or_else(||res.hover_pos());
    let probe=if res.drag_started(){ui.input(|i|i.pointer.press_origin()).or(pointer)}else{pointer};
    let mut hit=None;let mut best=8.;
    let mut all=std::collections::BTreeSet::new();
    let mut marks=Vec::new();
    for (index,(name,base)) in values.iter().enumerate(){
        if solo && name.as_str()!=selected.as_str(){continue}
        let primary=name.as_str()==selected.as_str();
        let color=curve_color(index);
        let Some(c)=l.scalar_channels.get(name).filter(|c|!c.keys.is_empty()) else{
            if primary{gp.line_segment([pt(start,*base),pt(end,*base)],Stroke::new(1.,color));}
            continue
        };
        // Draw the actual cubic in screen space, including vertical tangents.
        let stroke=Stroke::new(if primary{2.3}else{1.2},if primary{color}else{color.gamma_multiply(0.65)});
        let first=start.floor() as u32;
        let last=end.ceil() as u32;
        let mut times=vec![first];
        times.extend(c.keys.range(first+1..last).map(|(&t,_)|t));
        times.push(last);
        for pair in times.windows(2) {
            let (a,b)=(pair[0],pair[1]);
            let (Some(ya),Some(yb))=(c.sample(a),c.sample(b)) else{continue};
            let (p0,p3)=(pt(a as f32,ya),pt(b as f32,yb));
            if let Some((&left,k))=c.keys.range(..=a).next_back()
                && let Some((&right,next))=c.keys.range(b..).next() {
                if c.discrete || k.interpolation==Interpolation::Hold {
                    gp.line_segment([p0,pos2(p3.x,p0.y)],stroke);
                    if ya!=yb {gp.line_segment([pos2(p3.x,p0.y),p3],stroke);}
                    continue
                }
                if k.interpolation==Interpolation::Bezier {
                    let dt=(right-left) as f32;
                    let points=[
                        pt(left as f32,k.value),
                        pt(left as f32+k.outgoing[0].clamp(0.,dt),k.value+k.outgoing[1]),
                        pt(left as f32+(dt+next.incoming[0]).clamp(0.,dt),next.value+next.incoming[1]),
                        pt(right as f32,next.value),
                    ];
                    let cubic=egui::epaint::CubicBezierShape::from_points_stroke(points,false,C::TRANSPARENT,stroke);
                    gp.add(egui::Shape::line(cubic.flatten(Some(0.25)),stroke));
                    continue
                }
            }
            gp.line_segment([p0,p3],stroke);
        }
        for (&f,k) in &c.keys{
            let q=pt(f as f32,k.value);
            if !r.contains(q){continue}
            let key=(name.clone(),f);
            marks.push((key.clone(),q));all.insert(f);
            let picked=keys.contains(&key);
            diamond(&gp,q,if picked{6.}else{4.},if picked{C::WHITE}else{color},Stroke::new(1.,C::BLACK));
            let mut test=|at:Pos2,kind:u8|{
                if let Some(m)=probe && m.distance(at)<best{best=m.distance(at);hit=Some((key.clone(),kind));}
            };
            test(q,0);
            if primary && !c.discrete{
                for (kind,h) in [(1,k.incoming),(2,k.outgoing)]{
                    let enabled=if kind==1{c.keys.range(..f).next_back().is_some_and(|(_,a)|a.interpolation==Interpolation::Bezier)}else{k.interpolation==Interpolation::Bezier};
                    if !enabled{continue}
                    let at=pt(f as f32+h[0],k.value+h[1]);
                    gp.line_segment([q,at],Stroke::new(1.,color));gp.circle_filled(at,4.,C::YELLOW);
                    if r.contains(at){test(at,kind);}
                }
            }
        }
    }
    for f in all{
        let q=pos2(pt(f as f32,lo).x,lane);
        diamond(&p,q,5.,if keys.iter().any(|k|k.1==f){ACCENT}else{T.text_dim},Stroke::new(1.,C::BLACK));
        if probe.is_some_and(|m|m.distance(q)<8.){hit=Some(((String::new(),f),3));}
    }
    let x=pt(*frame as f32,lo).x;
    if x>=r.left() && x<=r.right(){
        ruler.vline(x,tick_top..=r.bottom(),Stroke::new(1.5,T.playhead));
        let w=(frame.to_string().len() as f32*7.+10.).max(22.);
        let center=pos2(x.max(r.left()+w/2.).min(r.right()-w/2.),tick_top-12.);
        ruler.rect_filled(Rect::from_center_size(center,vec2(w,20.)),3.,T.playhead);
        ruler.text(center,egui::Align2::CENTER_CENTER,frame.to_string(),crate::theme::font(crate::theme::Type::Caption),T.ink);
    }
    let add=ui.input(|i|i.modifiers.shift||i.modifiers.command);
    if res.clicked() || res.drag_started(){
        res.request_focus();
        if let Some(from)=probe{
            let (key,kind)=hit.clone().unwrap_or_else(||((selected.clone(),time(from.x)),if from.y<r.top(){4}else{5}));
            let old=keys.clone();
            if kind<=3{
                let picked=if kind==3{marks.iter().filter(|(k,_)|k.1==key.1).map(|(k,_)|k.clone()).collect::<Picks>()}else{vec![key.clone()]};
                if !add && !(res.drag_started() && picked.iter().all(|k|keys.contains(k))){keys.clear();}
                for k in picked{
                    if add && res.clicked() && keys.contains(&k){keys.retain(|v|v!=&k);}else if !keys.contains(&k){keys.push(k);}
                }
                if kind!=3{*selected=key.0.clone();}
                *frame=key.1;
            }else{
                if !add{keys.clear();}
                if res.clicked()||kind==4{*frame=key.1;}
            }
            if res.drag_started(){drag=Some(Drag{from,kind,key,source:snapshot(l,&keys),old,range:[lo,hi]});}
        }
    }
    if choices.is_none() && res.double_clicked() && !locked && hit.is_none() && let Some(q)=pointer.filter(|q|r.contains(*q)){
        let f=time(q.x);let c=l.scalar_channels.entry(selected.clone()).or_default();

        let y=
            if c.discrete{(val(q.y)>=0.5) as u8 as f32}else{val(q.y)};
        let mut k=ScalarKey::new(y);k.interpolation=Interpolation::Bezier;if c.discrete{k.interpolation=Interpolation::Hold;}
        c.keys.entry(f).or_insert(k);*frame=f;keys=vec![(selected.clone(),f)];
    }
    if let Some(d)=&drag && let Some(q)=pointer && (res.dragged()||res.drag_stopped()){
        match d.kind {
            4=>*frame=time(q.x),
            5=>{
                let area=Rect::from_two_pos(d.from,q);
                gp.rect_filled(area,0.,ACCENT.gamma_multiply(0.15));
                gp.rect_stroke(area,0.,Stroke::new(1.,ACCENT),egui::StrokeKind::Inside);
                keys=if add{d.old.clone()}else{Vec::new()};
                for (k,at) in &marks{if area.contains(*at)&&!keys.contains(k){keys.push(k.clone());}}
            }
            0|3 if !locked=>{
                let dx=((q.x-d.from.x)*span/r.width()).round() as i64;
                let dy=if d.kind==3||ui.input(|i|i.modifiers.alt){0.}else{val(q.y)-val(d.from.y)};
                let by=retime(l,&mut keys,&d.source,dx,dy,frames);
                *frame=(d.key.1 as i64+by) as u32;
            }
            1|2 if !locked=>{
                if let Some(c)=l.scalar_channels.get_mut(&d.key.0){
                    let f=d.key.1;
                    let prev=c.keys.range(..f).next_back().map_or(1,|(&n,_)|n);
                    let next=c.keys.range(f.saturating_add(1)..).next().map_or(frames,|(&n,_)|n);
                    if let Some(k)=c.keys.get_mut(&f){
                        let dx=(q.x-pt(f as f32,k.value).x)*span/r.width();
                        let dx=if d.kind==1{dx.clamp(prev as f32-f as f32,0.)}else{dx.clamp(0.,(next as f32-f as f32).max(0.))};
                        let dy=val(q.y)-k.value;
                        let (h,other)=if d.kind==1{(&mut k.incoming,&mut k.outgoing)}else{(&mut k.outgoing,&mut k.incoming)};
                        *h=[dx,dy];if linked && dx.abs()>1e-4{other[1]=other[0]*dy/dx;}
                    }
                }
            }
            _=>{}
        }
    }
    if !ui.input(|i|i.pointer.primary_down()){drag=None;}
    ui.data_mut(|d|d.insert_temp(egui::Id::unique("scenic_graph_focus"),res.id));
    if res.has_focus(){
        ui.memory_mut(|m|m.set_focus_lock_filter(res.id,egui::EventFilter{horizontal_arrows:true,..Default::default()}));
        let mut dx=0;
        ui.input_mut(|i|{
            for (k,a) in [(egui::Key::C,1),(egui::Key::X,2),(egui::Key::V,3)]{if i.consume_key(egui::Modifiers::COMMAND,k){action=a;}}
            for e in &i.events {match e{egui::Event::Copy=>action=1,egui::Event::Cut=>action=2,egui::Event::Paste(_)=>action=3,_=>{}}}
            if i.consume_key(egui::Modifiers::NONE,egui::Key::Delete){action=4;}
            for (m,amount) in [(egui::Modifiers::SHIFT,10),(egui::Modifiers::NONE,1)]{
                if i.consume_key(m,egui::Key::ArrowLeft){dx-=amount;}
                if i.consume_key(m,egui::Key::ArrowRight){dx+=amount;}
            }
        });
        if !locked && dx!=0 && !keys.is_empty(){
            let source=snapshot(l,&keys);let by=retime(l,&mut keys,&source,dx,0.,frames);
            *frame=(*frame as i64+by).clamp(1,frames as i64) as u32;
        }
    }
    if (action==1||action==2)&&!keys.is_empty(){
        let clip=snapshot(l,&keys);ui.data_mut(|d|d.insert_temp(clip_id,clip));
    }
    if !locked && (action==2||action==4){remove(l,&keys);keys.clear();}
    if !locked && action==3 && let Some(clip)=ui.data(|d|d.get_temp::<Clip>(clip_id)){
        let first=clip.iter().map(|k|k.1).min().unwrap_or(0);
        let single=clip.iter().all(|k|k.0==clip[0].0);
        keys.clear();
        for (mut n,f,k) in clip{
            if single && choices.is_none_or(|m|m.contains_key(&n)==m.contains_key(selected.as_str())) && l.scalar_channels.get(&n).is_some_and(|c|c.discrete)==l.scalar_channels.get(selected).is_some_and(|c|c.discrete){n=selected.clone();}
            let at=frame.saturating_add(f-first);
            if at>frames||!values.iter().any(|(a,_)|a==&n){continue}
            if let Some(options)=choices{
                if options.get(&n).is_some_and(|items|!items.iter().any(|(v,_)|*v as f32==k.value)){continue}
                if l.scalar_channels.get(&n).and_then(|c|c.sample(at)).or_else(||l.defaults.get(&n).copied())==Some(k.value){continue}
            }
            let c=l.scalar_channels.entry(n.clone()).or_default();
            c.keys.insert(at,k);keys.push((n,at));
        }
    }
    if res.hovered() && let Some(q)=res.hover_pos().filter(|q|r.contains(*q)){
        text(pos2(r.right()-5.,r.bottom()-10.),egui::Align2::RIGHT_CENTER,format!("{}   f {}   {:.3}",channel_label(selected),time(q.x),val(q.y)));
    }
    ui.data_mut(|d|{
        d.insert_temp(kid,keys);d.insert_temp(id.with("linked"),linked);d.insert_temp(id.with("solo"),solo);
        d.insert_temp(id.with("zoom"),zoom);d.insert_temp(id.with("pan"),pan);
        if let Some(v)=drag{d.insert_temp(id.with("drag"),v);}else{d.remove::<Drag>(id.with("drag"));}
    });
}

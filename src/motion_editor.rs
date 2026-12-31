use super::*;
use crate::motion::Time;
use std::collections::{BTreeSet,BTreeMap};
type Palette=BTreeMap<String,C>;
type EditSet=BTreeSet<String>;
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
    editor(ui,layer,frame,frames,None,None,&[]);
}

/// Workspace transport owns the channel selector; use its filter in the graph.
pub fn show_workspace<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32,id:egui::Id){
    editor(ui,layer,frame,frames,None,Some(id),&[]);
}

pub type ChannelChoices=std::collections::BTreeMap<String,Vec<(u64,String)>>;

/// Use the same graph and property list, with keys authored by value changes.
pub fn show_channels<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32,choices:&ChannelChoices){
    editor(ui,layer,frame,frames,Some(choices),None,&[]);
}

pub fn show_filtered_channels<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32,choices:&ChannelChoices,id:egui::Id){
    editor(ui,layer,frame,frames,Some(choices),Some(id),&[]);
}
#[derive(Clone)]
pub struct Band {pub hidden:bool,pub open_start:bool,pub open_end:bool,pub start:f32,pub end:f32,pub locked:bool,pub color:[u8;3],pub name:String}
fn protected(bands:&[Band],t:f32)->bool{bands.iter().any(|b|b.locked && b.start<=t && t<=b.end)}
pub fn show_regions<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32,choices:&ChannelChoices,id:egui::Id,bands:&[Band]){
    editor(ui,layer,frame,frames,Some(choices),Some(id),bands);
}
pub(crate) fn paint_bands(p:&egui::Painter,area:Rect,bands:&[Band],x:impl Fn(f32)->f32,half:f32){
    if area.width()<10. || area.height()<1.{return}
    let p=p.with_clip_rect(p.clip_rect().intersect(area));
    let mut visible:Vec<_>=bands.iter().filter(|b|!b.hidden && x(b.end)+half>=area.left() && x(b.start)-half<=area.right()).collect();
    visible.sort_by(|a,b|a.start.total_cmp(&b.start));
    let mut ends=Vec::<f32>::new();
    let mut layout=Vec::new();
    for b in visible{
        let left=x(b.start)-half;
        let right=x(b.end)+half;
        let color=C::from_rgb(b.color[0],b.color[1],b.color[2]);
        let text=p.layout_no_wrap(b.name.clone(),egui::FontId::proportional(11.),color);
        let extra=if b.locked{16.}else{0.};
        let pos=(left+7.).clamp(area.left()+1.,(area.right()-text.size().x-extra-2.).max(area.left()+1.));
        let pos=if right-left<text.size().x+extra+14. {
            if right+text.size().x+extra+4.<area.right(){right+4.}
            else if left-text.size().x-extra-4.>area.left(){left-text.size().x-extra-4.}
            else{pos}
        }else{pos};
        let lane=ends.iter().position(|end|*end+4.<left.min(pos)).unwrap_or(ends.len());
        if lane==ends.len(){ends.push(0.);}
        ends[lane]=right.max(pos+text.size().x+extra);
        layout.push((b,left,right,pos,color,text,lane));
    }
    let step=(area.height()/ends.len().max(1) as f32).min(17.);
    for (b,left,right,pos,color,text,lane) in layout{
        let y=area.center().y+(lane as f32-(ends.len() as f32-1.)*0.5)*step;
        let h=(step*0.38).min(6.);
        let stroke=Stroke::new(1.6,color);
        let hook=((right-left)*0.35).clamp(1.,5.);
        for (edge,dir,open) in [(left,1.,b.open_start),(right,-1.,b.open_end)]{
            if open || edge<area.left()-6. || edge>area.right()+6.{continue}
            p.vline(edge,y-h..=y+h,stroke);
            for yy in [y-h,y+h]{p.line_segment([pos2(edge,yy),pos2(edge+dir*hook,yy)],stroke);}
        }
        let at=pos2(pos,y-text.size().y*0.5);
        let width=text.size().x;
        p.rect_filled(Rect::from_min_size(at-vec2(1.,0.),vec2(width+if b.locked{17.}else{2.},text.size().y)),2.,C::from_black_alpha(185));
        p.galley(at,text,color);
        if b.locked{crate::icons::draw(&p,Rect::from_center_size(pos2(pos+width+9.,y),vec2(13.,13.)),"lock",color);}
    }
}
fn align(k:&mut crate::motion::ScalarKey,kind:u8){
    let (h,other)=if kind==1{(k.incoming,&mut k.outgoing)}else{(k.outgoing,&mut k.incoming)};
    if h[0].abs()>1e-7{
        if other[0].abs()<1e-7{other[0]=-h[0];}
        other[1]=other[0]*h[1]/h[0];
    }else{*other=[-h[0],-h[1]];}
}
fn catalog(l:&Animation,f:u32)->Vec<(String,f32)>{
            let mut catalog=l.defaults.clone();
            catalog.retain(|name,_|l.scalar_channels.get(name).is_some_and(|c|!c.keys.is_empty()));
            for (name,c) in &l.scalar_channels {if !c.keys.is_empty(){catalog.entry(name.clone()).or_insert_with(||c.sample(f).unwrap_or(0.));}}
            let mut items:Vec<_>=catalog.into_iter().collect();
            items.sort_by_key(|(name,_)|!name.contains("/transform/"));
            items
}
pub fn channel_menu(ui:&mut Ui,filter_id:egui::Id,l:&Animation,f:u32){
            let values=catalog(l,f);
            let mut hidden=ui.data(|d|d.get_temp::<Vec<String>>(filter_id)).unwrap_or_default();
            let mut query=ui.data(|d|d.get_temp::<String>(filter_id.with("query"))).unwrap_or_default();
            let count=values.iter().filter(|(n,_)|!hidden.contains(n)).count();
            ui.menu_button(format!("Channels {}/{}",count,values.len()),|ui|{
                ui.horizontal(|ui|{
                    if ui.button("All").clicked(){hidden.clear();}
                    if ui.button("None").clicked(){hidden=values.iter().map(|(n,_)|n.clone()).collect();}
                    if values.iter().any(|(n,_)|n.contains("/transform/")) && ui.button("Transform").clicked(){
                        hidden=values.iter().filter(|(n,_)|!n.contains("/transform/")).map(|(n,_)|n.clone()).collect();
                        query.clear();
                    }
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
fn editor<D>(ui:&mut Ui,layer:&mut Layer<D>,frame:&mut u32,frames:u32,choices:Option<&ChannelChoices>,external:Option<egui::Id>,bands:&[Band]){
        let changes_only=choices.is_some();
        let f=*frame;
        let locked=layer.locked;
        let l=&mut layer.animation;
        let independent_id=ui.scope_id().with("independent_mode");
        let mut independent=external.is_some() || changes_only || ui.data_mut(|d|d.get_temp::<bool>(independent_id)).unwrap_or(true);
        let filter_id=external.unwrap_or_else(||ui.scope_id().with("channel_filter"));
        if external.is_none(){ui.horizontal(|ui|{
            if !changes_only {ui.selectable_value(&mut independent,true,"Channels");
            ui.selectable_value(&mut independent,false,"Span easing");}
            ui.separator();ui.strong(&layer.name);
            if independent {channel_menu(ui,filter_id,l,f);}
        });}
        let hidden=ui.data(|d|d.get_temp::<Vec<String>>(filter_id)).unwrap_or_default();
        let values=catalog(l,f);
        if !changes_only {ui.data_mut(|d|d.insert_temp(independent_id,independent));}
        if independent {
            let values:Vec<_>=values.into_iter().filter(|(n,_)|!hidden.contains(n)).collect();
            let id=filter_id.with("scalar_channel");
            let mut edits=ui.data(|d|d.get_temp::<EditSet>(id.with("edits"))).unwrap_or_default();
            let mut palette=ui.data(|d|d.get_temp::<Palette>(id.with("colors"))).unwrap_or_default();
            edits.retain(|n|values.iter().any(|(a,_)|a==n));
            let mut selected=ui.data_mut(|d|d.get_temp::<String>(id)).unwrap_or_default();
            if !values.iter().any(|(k,_)|*k==selected){selected=values.first().map(|(k,_)|k.clone()).unwrap_or_default();}
            let isolate=id.with("isolate");
            let mut saved=ui.data(|d|d.get_temp::<(String,EditSet)>(isolate));
            if saved.as_ref().is_some_and(|(n,_)|!edits.contains(n)){saved=None;}
            // AC dock layout: property list at left, graph at right, fixed header.
            let body=ui.available_rect_before_wrap();
            let split_id=ui.scope_id().with("motion_channel_list_width");
            let min_w=100.0_f32.min(body.width()*0.4);
            let max_w=(body.width()-140.).max(min_w);
            let mut list_w=ui.data(|d|d.get_temp::<f32>(split_id)).unwrap_or(180.).clamp(min_w,max_w);
            let split=Rect::from_min_max(pos2(body.left()+list_w,body.top()),pos2(body.left()+list_w+6.,body.bottom()));
            let resize=ui.interact(split,split_id,Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
            if resize.dragged(){list_w=(list_w+ui.input(|i|i.pointer.delta().x)).clamp(min_w,max_w);ui.data_mut(|d|d.insert_temp(split_id,list_w));}
            ui.painter().vline(body.left()+list_w+3.,body.top()..=body.bottom(),Stroke::new(1.,if resize.hovered()||resize.dragged(){T.text}else{T.hover}));
            let left=Rect::from_min_max(body.min,pos2(body.left()+list_w,body.bottom()));
            let right=Rect::from_min_max(pos2(left.right()+6.,body.top()),body.max);
            {let mut child=ui.new_child(egui::UiBuilder::new().id_salt("channel_list_pane").max_rect(left));let ui=&mut child;
                ui.set_clip_rect(left.intersect(ui.clip_rect()));
                ui.horizontal(|ui|{ui.strong("Edit");
                    if ui.small_button("All").clicked(){saved=None;edits.extend(values.iter().map(|v|v.0.clone()));}
                    if ui.small_button("None").clicked(){saved=None;edits.clear();}
                    ui.label(format!("{} / {}",edits.len(),values.len()));});
                ui.separator();
                egui::ScrollArea::vertical().id_salt("channel_list").max_height(ui.available_height().max(0.)).show(ui,|ui|{
                    for (name,_) in &values {ui.push_id(name,|ui|{ui.horizontal(|ui|{
                        ui.spacing_mut().item_spacing.x/=3.;
                        let active=selected==*name;
                        let keyed=l.scalar_channels.get(name).is_some_and(|c|c.keys.contains_key(&Time::from(f)));
                        let mut edit=edits.contains(name);
                        if ui.checkbox(&mut edit,"").on_hover_text("Edit this curve. Ctrl-click to isolate or restore").changed(){
                            if ui.input(|i|i.modifiers.ctrl){
                                let restore=saved.as_ref().is_some_and(|(n,_)|n==name);
                                let previous=saved.take().map_or_else(||edits.clone(),|(_,set)|set);
                                if restore{
                                    edits=previous;edits.retain(|n|values.iter().any(|v|&v.0==n));
                                }else{
                                    saved=Some((name.clone(),previous));
                                    edits.clear();edits.insert(name.clone());
                                }
                                edit=edits.contains(name);
                            }else{
                                saved=None;
                                if edit{edits.insert(name.clone());}else{edits.remove(name);}
                            }
                            if edit{selected=name.clone();}
                            ui.data_mut(|d|d.remove::<Picks>(id.with("keys")));
                        }
                        let rgb=curve_color(name,&palette).to_srgba_unmultiplied();
                        let mut tint=[rgb[0],rgb[1],rgb[2]];
                        let response=ui.scope(|ui|{ui.spacing_mut().interact_size*=0.75;ui.color_edit_button_srgb(&mut tint)}).inner;
                        if response.changed(){palette.insert(name.clone(),C::from_rgb(tint[0],tint[1],tint[2]));}
                        if response.secondary_clicked(){palette.remove(name);}
                        response.on_hover_text("Curve color · Right click to reset");
                        let color=curve_color(name,&palette);
                        let key_width=if !changes_only || keyed{28.+ui.spacing().item_spacing.x}else{0.};
                        let (box_rect,label)=ui.allocate_exact_size(vec2((ui.available_width()-key_width).max(1.),22.),Sense::click());
                        let paint=ui.painter_at(box_rect);
                        if active || label.hovered(){paint.rect_filled(box_rect,2.,if active{T.active}else{T.hover});}
                        paint.circle_filled(box_rect.left_center()+vec2(6.,0.),3.,color);
                        paint.text(box_rect.left_center()+vec2(15.,0.),egui::Align2::LEFT_CENTER,channel_label(name),egui::FontId::proportional(12.),if keyed{ACCENT}else{T.text});
                        if label.clicked(){if !edit{saved=None;edits.insert(name.clone());}selected=name.clone();ui.data_mut(|d|d.remove::<Picks>(id.with("keys")));}
                        label.on_hover_text(name.as_str());
                        if !changes_only || keyed {
                            ui.add_enabled_ui(!locked && edit && !protected(bands,f as f32),|ui|{
                                if crate::icons::button(ui,if keyed{"channel-key-on"}else{"channel-key-off"},if keyed{"Remove channel key"}else{"Insert channel key"},keyed){
                                    selected=name.clone();ui.data_mut(|d|d.remove::<Picks>(id.with("keys")));
                                    if let Some(c)=l.scalar_channels.get_mut(name){
                                        if keyed{c.delete_key(&Time::from(f));}else if let Some(value)=c.sample(f){let mut k=crate::motion::ScalarKey::new(value);k.interpolation=if c.discrete{crate::motion::Interpolation::Hold}else{crate::motion::Interpolation::Bezier};c.keys.insert(f,k);}
                                    }
                                }
                            });
                        }
                    });});}
                });
            }
            let mut child=ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(right));
            child.set_clip_rect(right.intersect(ui.clip_rect()));
            ui.data_mut(|d|{d.insert_temp(id.with("edits"),edits.clone());d.insert_temp(id.with("colors"),palette.clone());});
            if !edits.contains(&selected) && let Some(n)=edits.first(){selected=n.clone();}
            let isolated=saved.is_some();
            ui.data_mut(|d|{if let Some(state)=saved{d.insert_temp(isolate,state);}else{d.remove::<(String,EditSet)>(isolate);}});
            let mut values=values;
            if isolated{values.retain(|(n,_)|edits.contains(n));}
            graph(&mut child,id,l,&values,&mut selected,frame,frames,locked,choices,&edits,&palette,bands);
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
    if let Some((prefix,part))=name.split_once("/transform/"){
        let id=prefix.strip_prefix("curve/").unwrap_or(prefix);
        return format!("#{id} {}",part.replace('/'," "));
    }
    name.replace('/'," / ")
}

use crate::motion::{Interpolation,ScalarKey};
type Picks=Vec<(String,Time)>;
type Clip=Vec<(String,Time,ScalarKey)>;
fn curve_color(name:&str,palette:&Palette)->C{
    if let Some(&v)=palette.get(name){return v}
    let lower=name.to_ascii_lowercase();
    let parts:Vec<_>=lower.split(|c:char|!c.is_ascii_alphanumeric()).filter(|s|!s.is_empty()).collect();
    let color=parts.iter().any(|p|matches!(*p,"rgb"|"rgba"|"color"|"colour"|"stroke"|"fill"));
    for &p in parts.iter().rev(){
        match p{
            "x"|"r"|"red"|"fillr"|"stroker"=>return C::from_rgb(250,86,84),
            "y"|"g"|"green"|"fillg"|"strokeg"=>return C::from_rgb(72,221,108),
            "b"|"blue"|"fillb"|"strokeb"=>return C::from_rgb(80,147,255),
            "alpha"|"opacity"|"filla"|"strokea"=>return C::WHITE,
            "a" if color || parts.len()==1 || lower.ends_with("/a")=>return C::WHITE,
            "0"|"1"|"2"|"3" if color && Some(&p)==parts.last()=>return [C::from_rgb(250,86,84),C::from_rgb(72,221,108),C::from_rgb(80,147,255),C::WHITE][p.parse::<usize>().unwrap()],
            _=>{}
        }
    }
    ACCENT
}
fn snapshot(l:&Animation,keys:&Picks)->Clip{
    keys.iter().filter_map(|(n,f)|Some((n.clone(),*f,*l.scalar_channels.get(n)?.keys.get(f)?))).collect()
}
fn remove(l:&mut Animation,keys:&Picks){
    for (n,f) in keys {if let Some(c)=l.scalar_channels.get_mut(n){c.keys.remove(f);}}
}
// Move atomically. An unselected neighbour cannot be overwritten or crossed.
fn retime(l:&mut Animation,keys:&mut Picks,source:&Clip,dx:f32,dy:f32,bands:&[Band])->Option<f32>{
    let (mut low,mut high)=(f32::NEG_INFINITY,f32::INFINITY);
    let mut seen=BTreeSet::new();
    for (n,f,_) in source {
        low=low.max(1.-f.get());
        let c=l.scalar_channels.get(n)?;
        for &t in c.keys.times(){
            if keys.iter().any(|(a,b)|a==n && *b==t){continue}
            let d=t.get()-f.get();
            if d<0.{low=low.max(t.get().next_up()-f.get())}else{high=high.min(t.get().next_down()-f.get())}
        }
    }
    if low>high || source.is_empty(){return None}
    let shift=dx.clamp(low,high);
    if !shift.is_finite() || source.iter().any(|(_,t,_)|!(t.get()+shift).is_finite()){return None}
    for (n,f,_) in source{
        let t=Time::new((f.get()+shift).max(1.));
        if protected(bands,f.get()) || protected(bands,t.get()) || !seen.insert((n,t)) || (l.scalar_channels.get(n)?.keys.contains_key(&t) && !keys.iter().any(|(a,b)|a==n && *b==t)){return None}
    }
    remove(l,keys);keys.clear();
    for (n,f,k) in source{
        let t=Time::new((f.get()+shift).max(1.));
        let mut key=*k;
        let c=l.scalar_channels.entry(n.clone()).or_default();
        if !c.discrete && (key.value+dy).is_finite(){key.value+=dy;}
        c.keys.insert(t,key);keys.push((n.clone(),t));
    }
    Some(shift)
}
#[derive(Clone)]
struct Drag {
    from:Pos2, kind:u8, key:(String,Time), source:Clip, old:Picks, view:[f32;4],
}
fn graph(ui:&mut Ui,id:egui::Id,l:&mut Animation,values:&[(String,f32)],selected:&mut String,frame:&mut u32,frames:u32,locked:bool,choices:Option<&ChannelChoices>,edits:&EditSet,palette:&Palette,bands:&[Band]){
    if values.is_empty(){ui.label("Choose channels in the filter.");return}
    let kid=id.with("keys");
    let mut keys=ui.data(|d|d.get_temp::<Picks>(kid)).unwrap_or_default();
    let mut drag=ui.data(|d|d.get_temp::<Drag>(id.with("drag")));
    if !ui.input(|i|i.pointer.primary_down()) && !ui.input(|i|i.pointer.any_released()){drag=None;}
    let mut action=0;
    let clip_id=egui::Id::unique("scenic_motion_clipboard");
    let allowed=|n:&str|edits.contains(n);
    keys.retain(|(n,f)|allowed(n)&&l.scalar_channels.get(n).is_some_and(|c|c.keys.contains_key(f)));
    if drag.as_ref().is_some_and(|d|d.source.iter().any(|(n,_,_)|!allowed(n))){drag=None;}
    let channels:EditSet=edits.get(selected.as_str()).cloned().into_iter().collect();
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
        let writable=keys.iter().all(|(_,t)|!protected(bands,t.get()));
        ui.add_enabled_ui(writable,|ui|{
        if keys.len()==1{
            let (name,at)=keys[0].clone();
            if let Some(c)=l.scalar_channels.get_mut(&name) && let Some(k)=c.keys.get_mut(&at){
                ui.label("Value");
                let mut value=k.value;
                            if let Some(items)=choices.and_then(|all|all.get(&name)){
                                let label=items.iter().find(|(v,_)|*v as f32==value).map_or("Missing",|(_,label)|label.as_str());
                                egui::ComboBox::from_id_salt("choice").width(65.).selected_text(label).show_ui(ui,|ui|{
                                    for (v,label) in items{ui.selectable_value(&mut value,*v as f32,label.as_str());}
                                });
                            }else if c.discrete{let mut on=value>=0.5;if ui.checkbox(&mut on,"").changed(){value=if on{1.}else{0.};}}else{ui.add_sized([65.,20.],egui::DragValue::new(&mut value).speed(0.01).max_decimals(6));}
                if value.is_finite(){k.value=value;}
            }
        }
        if let Some(first)=keys.first().map(|(_,t)|t.get()){
            let mut t=first;
            if ui.add(egui::DragValue::new(&mut t).range(1.0..=f32::MAX).speed(0.01).prefix("Time ").max_decimals(5)).changed() && t.is_finite(){
                let source=snapshot(l,&keys);
                if let Some(by)=retime(l,&mut keys,&source,t-first,0.,bands){
                    *frame=(first+by).round().clamp(1.,frames as f32) as u32;
                }
            }
        }
    let mut targets=keys.clone();
        if same {
            let times:std::collections::BTreeSet<_>=keys.iter().map(|k|k.1).collect();
            targets.clear();
            for (name,_) in values {
                if !allowed(name){continue}
                if let Some(c)=l.scalar_channels.get(name){
                    for &f in &times{if !protected(bands,f.get()) && c.keys.contains_key(&f){targets.push((name.clone(),f));}}
                }
            }
        }
        let mode=targets.iter().filter_map(|(n,t)|l.scalar_channels.get(n)?.keys.get(t).map(|k|k.interpolation)).next();
        let caption=mode.filter(|m|targets.iter().all(|(n,t)|l.scalar_channels.get(n).and_then(|c|c.keys.get(t)).is_some_and(|k|k.interpolation==*m))).map_or_else(||"Interpolation".to_owned(),|m|format!("{m:?}"));
        ui.add_enabled_ui(targets.iter().any(|(n,_)|l.scalar_channels.get(n).is_some_and(|c|!c.discrete)),|ui|{
        egui::ComboBox::from_id_salt("interpolation").selected_text(caption).show_ui(ui,|ui|{
        for m in [Interpolation::Hold,Interpolation::Linear,Interpolation::Bezier]{
            let on=targets.iter().all(|(n,f)|l.scalar_channels.get(n).and_then(|c|c.keys.get(f)).is_some_and(|k|k.interpolation==m));
            if ui.selectable_label(on,format!("{m:?}")).clicked(){
                for (n,f) in &targets{if let Some(c)=l.scalar_channels.get_mut(n).filter(|c|!c.discrete){
                    if let Some(k)=c.keys.get_mut(f){k.interpolation=m;}
                }}
            }
        }
        });});
        ui.menu_button("Ease",|ui|{
            for (label,left,right) in [("Ease in",0.,1.),("Ease out",1.,0.),("Smooth",0.,0.)]{
                if ui.button(label).clicked(){
                    for (n,f) in &targets{
                        let Some(c)=l.scalar_channels.get_mut(n).filter(|c|!c.discrete) else{continue};
                        let Some((&end,b))=c.keys.range((std::ops::Bound::Excluded(*f),std::ops::Bound::Unbounded)).next() else{continue};
                        if protected(bands,end.get()){continue}
                        let end_value=b.value;
                        let Some(a)=c.keys.get_mut(f) else{continue};
                        let dx=(end.get()-f.get())/3.;
                        let dy=(end_value-a.value)/3.;
                        a.interpolation=Interpolation::Bezier;
                        a.outgoing=[dx,left*dy];if !a.split{align(a,2);}
                        if let Some(b)=c.keys.get_mut(&end){b.incoming=[-dx,-right*dy];if !b.split{align(b,1);}}
                    }
                    ui.close();
                }
            }
        });

        });
    });});
    let (rect,_)=ui.allocate_exact_size(ui.available_size().max(vec2(1.,1.)),Sense::hover());
    let res=ui.interact(rect,id.with("graph_canvas"),Sense::click_and_drag());
    if rect.width()<120.||rect.height()<75.{return}
    let r=Rect::from_min_max(rect.min+vec2(54.,24.),rect.max-vec2(10.,8.));
    let view_id=id.with("viewport");
    let mut stored=ui.data(|d|d.get_temp::<[f32;4]>(view_id));
    let shortcuts=ui.is_enabled() && (res.has_focus() || !ui.ctx().egui_wants_keyboard_input());
    let fit=shortcuts && ui.input_mut(|i|i.consume_key(egui::Modifiers::NONE,egui::Key::Home)||i.consume_key(egui::Modifiers::NONE,egui::Key::F));
    if fit || stored.is_none(){
        let (mut x0,mut x1,mut y0,mut y1)=(f32::INFINITY,f32::NEG_INFINITY,f32::INFINITY,f32::NEG_INFINITY);
        for (name,v) in values{
            if !edits.is_empty() && !edits.contains(name){continue}
            if let Some(c)=l.scalar_channels.get(name).filter(|c|!c.keys.is_empty()){
                for (&t,k) in c.keys.iter(){
                    x0=x0.min(t.get());x1=x1.max(t.get());
                    y0=y0.min(k.value);y1=y1.max(k.value);
                    if !c.discrete{
                        for h in [k.incoming,k.outgoing]{y0=y0.min(k.value+h[1]);y1=y1.max(k.value+h[1]);}
                    }
                }
            }else{y0=y0.min(*v);y1=y1.max(*v);}
        }
        if !fit || !x0.is_finite(){x0=1.;x1=frames.max(2) as f32;}else if x0>=x1{x0-=1.;x1+=1.;}
        if y0>y1{y0=0.;y1=1.;}
        let px=(x1-x0)*0.06;let py=((y1-y0)*0.12).max(0.1);
        stored=Some([x0-px,x1+px,y0-py,y1+py]);
        if fit{ui.ctx().request_repaint();}
    }
    let mut view=stored.unwrap();
    let nav=|v:[f32;4],origin:Pos2,dx:f32,dy:f32,zx:f32,zy:f32|{
        let [a,b,c,d]=v;
        let x=(origin.x-r.left())/r.width();let y=(r.bottom()-origin.y)/r.height();
        let w=((b-a)*zx).clamp(0.02,1e7);let h=((d-c)*zy).clamp(1e-5,1e12);
        let left=(a+(b-a-w)*x-dx*(b-a)/r.width()).clamp(-1e7,1e7);
        let bottom=c+(d-c-h)*y+dy*(d-c)/r.height();
        if left+w>left && bottom+h>bottom{[left,left+w,bottom,bottom+h]}else{v}
    };
    if let Some(q)=res.hover_pos() && drag.is_none(){
        let wheel=ui.input(|i|i.smooth_scroll_delta.y);
        if wheel!=0.{let z=(-wheel*0.006).clamp(-2.,2.).exp();view=nav(view,q,0.,0.,z,z);}
    }
    if let Some(d)=&drag && d.kind>=6 && let Some(q)=res.interact_pointer_pos(){
        let delta=q-d.from;
        view=match d.kind{
            7=>nav(d.view,d.from,0.,0.,(-delta.x*0.01).clamp(-8.,8.).exp(),1.),
            8=>nav(d.view,d.from,0.,0.,1.,(delta.y*0.01).clamp(-8.,8.).exp()),
            _=>nav(d.view,d.from,delta.x,delta.y,1.,1.),
        };
    }
    ui.data_mut(|d|d.insert_temp(view_id,view));
    let [start,end,lo,hi]=view;
    let span=end-start;
    let p=ui.painter_at(rect);p.rect_filled(rect,0.,T.panel_alt);
    p.rect_filled(Rect::from_min_max(rect.min,pos2(rect.right(),r.top())),0.,T.header);
    let pt=|f:f32,y:f32|pos2(r.left()+(f-start)*r.width()/span,r.bottom()-(y-lo)*r.height()/(hi-lo));
    let exact=|x:f32|start+(x-r.left())*span/r.width();
    let time=|x:f32|(start+(x-r.left())*span/r.width()).round().clamp(1.,frames as f32) as u32;
    let val=|y:f32|lo+(r.bottom()-y)*(hi-lo)/r.height();
    let text=|q,a,s:String|{p.text(q,a,s,egui::FontId::monospace(11.),T.text_dim);};
    let step=nice_step(hi-lo);
    for i in 0..16{let y=((lo/step).ceil()+i as f32)*step;if y>hi{break}
        let q=pt(start,y);p.line_segment([q,pt(end,y)],Stroke::new(1.,if y.abs()<1e-6{T.control_edge}else{T.separator}));
        text(q-vec2(5.,0.),egui::Align2::RIGHT_CENTER,format!("{y:.2}"));
    }
    let stride=nice_step(span*150./r.width()).ceil().max(1.) as u32;
    let ruler=p.with_clip_rect(p.clip_rect().intersect(Rect::from_min_max(pos2(r.left(),rect.top()),pos2(r.right(),r.bottom()))));
    let first=start.ceil().max(1.) as u32;
    let last=end.floor() as u32;
    let tick_top=rect.top()+24.;
    for f in (first.next_multiple_of(stride)..=last).step_by(stride as usize){
        let q=pt(f as f32,hi);
        p.line_segment([q,pt(f as f32,lo)],Stroke::new(1.,T.separator));
        ruler.text(pos2(q.x,tick_top-12.),egui::Align2::CENTER_CENTER,f.to_string(),crate::theme::font(crate::theme::Type::Caption),T.text_dim);
        ruler.vline(q.x,tick_top-4. ..=tick_top,Stroke::new(1.,T.text_dim));
    }
    let gp=p.with_clip_rect(r.intersect(ui.clip_rect()));
    paint_bands(&ruler,Rect::from_min_max(pos2(r.left(),rect.top()),pos2(r.right(),tick_top)),bands,|t|pt(t,lo).x,(r.width()/span*0.5).clamp(3.,10.));
    let pointer=res.interact_pointer_pos().or_else(||res.hover_pos());
    let probe=if res.drag_started(){ui.input(|i|i.pointer.press_origin()).or(pointer)}else{pointer};
    let mut hit=None;let mut best=8.;
    let mut marks=Vec::new();
    let mut nearest=7.0_f32;
    let mut hover=None;
    // Paint references underneath the editable set, without hit testing.
    for (name,base) in values.iter().filter(|(n,_)|!edits.contains(n))
        .chain(values.iter().filter(|(n,_)|edits.contains(n))) {
        let primary=edits.contains(name);
        let color=curve_color(name,palette);
        let stroke=Stroke::new(if primary{2.2}else{0.85},if primary{color}else{color.gamma_multiply(0.24)});
        let mut draw=|line:Vec<Pos2>,dashed:bool|{
            if primary && let Some(q)=res.hover_pos().filter(|q|r.contains(*q)){
                for ab in line.windows(2){
                    let v=ab[1]-ab[0];
                    let t=((q-ab[0]).dot(v)/v.length_sq().max(1e-10)).clamp(0.,1.);
                    let dist=q.distance(ab[0]+v*t);
                    if dist<nearest{nearest=dist;hover=Some((name,color,q));}
                }
            }
            if dashed {
                let a=line[0];let b=line[1];
                let v=b-a;
                let mut low=0_f32;let mut high=1_f32;
                if v.y!=0. {
                    let t=(r.top()-a.y)/v.y;let u=(r.bottom()-a.y)/v.y;
                    low=low.max(t.min(u));high=high.min(t.max(u));
                }
                if low<high && v.is_finite(){
                    let d=v.length();
                    let mut x=low*d;
                    while d.is_finite() && x<high*d && x+9.>x {
                        gp.line_segment([a+v*(x/d),a+v*((x+5.).min(high*d)/d)],Stroke::new(if primary{1.}else{0.6},stroke.color));
                        x+=9.;
                    }
                }
            }else{gp.add(egui::Shape::line(line,stroke));}
        };
        let Some(c)=l.scalar_channels.get(name).filter(|c|!c.keys.is_empty()) else{
            draw(vec![pt(start,*base),pt(end,*base)],false);continue
        };
        let mut prev:Option<(f32,ScalarKey)>=None;
        for (&t,&k) in c.keys.iter(){
            let b=t.get();
            if let Some((a,left))=prev{
                if b>=start && a<=end {
                    let dt=b-a;
                    let p0=pt(a,left.value);let p3=pt(b,k.value);
                    match if c.discrete{Interpolation::Hold}else{left.interpolation}{
                        Interpolation::Hold=>draw(vec![p0,pos2(p3.x,p0.y),p3],false),
                        Interpolation::Linear=>draw(vec![p0,p3],false),
                        Interpolation::Bezier=>{
                            let pts=[p0,pt(a+left.outgoing[0].clamp(0.,dt),left.value+left.outgoing[1]),
                                pt(b+k.incoming[0].clamp(-dt,0.),k.value+k.incoming[1]),p3];
                            draw(egui::epaint::CubicBezierShape::from_points_stroke(pts,false,C::TRANSPARENT,stroke).flatten(Some(0.3)),false);
                        }
                    }
                }
            }else if start<b{
                let stop=b.min(end);
                let slope=if !c.discrete && c.pre==PostExtrapolation::Slope {
                    c.keys.iter().nth(1).map_or(0.,|(&next,right)|match k.interpolation{
                        Interpolation::Linear=>(right.value-k.value)/(next.get()-b),
                        Interpolation::Bezier if k.outgoing[0].abs()>1e-6=>k.outgoing[1]/k.outgoing[0],
                        _=>0.,
                    })
                }else{0.};
                let pre=|x:f32|pt(x,k.value+(x-b)*slope);
                draw(vec![pre(start),pre(stop)],true);
            }
            prev=Some((b,k));
        }
        if let Some((a,last))=prev && end>a{
            let begin=a.max(start);
            draw(vec![pt(begin,c.sample_at(begin).unwrap_or(last.value)),pt(end,c.sample_at(end).unwrap_or(last.value))],true);
        }
        if !primary{continue}
        for (&f,k) in c.keys.iter(){
            let q=pt(f.get(),k.value);
            if !r.contains(q){continue}
            let key=(name.clone(),f);
            marks.push((key.clone(),q));
            let picked=keys.contains(&key);
            diamond(&gp,q,if picked{6.}else{4.},if picked{C::WHITE}else{color},Stroke::new(1.,C::BLACK));
            let mut test=|at:Pos2,kind:u8|{
                if let Some(m)=probe && m.distance(at)<best{best=m.distance(at);hit=Some((key.clone(),kind));}
            };
            test(q,0);
            if picked && !c.discrete{
                for (kind,h) in [(1,k.incoming),(2,k.outgoing)]{
                    let enabled=if kind==1{c.keys.range(..f).next_back().is_some_and(|(_,a)|a.interpolation==Interpolation::Bezier)}else{k.interpolation==Interpolation::Bezier};
                    if !enabled{continue}
                    let extent=if kind==1{
                        c.keys.range(..f).next_back().map(|(t,_)|t.get()-f.get())
                    }else{
                        c.keys.range((std::ops::Bound::Excluded(f),std::ops::Bound::Unbounded)).next().map(|(t,_)|t.get()-f.get())
                    };
                    let Some(extent)=extent else{continue};
                    let at=pt(f.get()+h[0].clamp(extent.min(0.),extent.max(0.)),k.value+h[1]);
                    gp.line_segment([q,at],Stroke::new(1.,color));gp.circle_filled(at,4.,C::YELLOW);
                    if r.contains(at){test(at,kind);}
                }
            }
        }
    }
    if let Some((name,color,q))=hover && !res.dragged(){
        let at=exact(q.x);
        let value=l.scalar_channels.get(name).and_then(|c|c.sample_at(at)).or_else(||l.defaults.get(name).copied()).unwrap_or_default();
        let label=format!("{}   f {:.3}    {:.4}",channel_label(name),at,value);
        let galley=p.layout_no_wrap(label,egui::FontId::proportional(13.),C::WHITE);
        let size=galley.size()+vec2(32.,12.);
        let corner=pos2((q.x+14.).min(rect.right()-size.x).max(rect.left()),if q.y+size.y+18.>rect.bottom(){q.y-size.y-12.}else{q.y+16.});
        let tip=ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip,id.with("curve_tip")));
        tip.rect_filled(Rect::from_min_size(corner,size),4.,C::from_rgb(23,23,29));
        tip.circle_filled(corner+vec2(12.,size.y*0.5),5.,color);
        tip.galley(corner+vec2(24.,6.),galley,C::WHITE);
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
            let (key,kind)=hit.clone().unwrap_or_else(||((selected.clone(),Time::from(time(from.x))),if from.y<r.top(){4}else{ui.input(|i|if i.modifiers.ctrl{7}else if i.modifiers.alt{8}else if i.modifiers.shift{5}else{6})}));
            if res.double_clicked() && matches!(kind,1|2) && !locked && !protected(bands,key.1.get())
                && let Some(k)=l.scalar_channels.get_mut(&key.0).and_then(|c|c.keys.get_mut(&key.1)){
                k.split=false;align(k,kind);
            }
            let old=keys.clone();
            if kind<=3{
                let picked=if kind==3{marks.iter().filter(|(k,_)|k.1==key.1).map(|(k,_)|k.clone()).collect::<Picks>()}else{vec![key.clone()]};
                if !add && !(res.drag_started() && picked.iter().all(|k|keys.contains(k))){keys.clear();}
                for k in picked{
                    if kind!=1 && kind!=2 && add && res.clicked() && keys.contains(&k){keys.retain(|v|v!=&k);}else if !keys.contains(&k){keys.push(k);}
                }
                if kind!=3 || keys.len()==1{*selected=key.0.clone();}
                *frame=key.1.frame().min(frames);
            }else{
                if kind==4{*frame=key.1.frame().min(frames);}else if kind==6 && res.clicked(){keys.clear();}
            }
            if res.drag_started(){drag=Some(Drag{from,kind,key,source:snapshot(l,&keys),old,view});}
        }
    }
    if choices.is_none() && edits.contains(selected.as_str()) && res.double_clicked() && !locked && hit.is_none() && let Some(q)=pointer.filter(|q|r.contains(*q) && !protected(bands,exact(q.x).max(1.))){
        let f=Time::new(exact(q.x).max(1.));let c=l.scalar_channels.entry(selected.clone()).or_default();

        let y=
            if c.discrete{(val(q.y)>=0.5) as u8 as f32}else{val(q.y)};
        let mut k=ScalarKey::new(y);k.interpolation=Interpolation::Bezier;if c.discrete{k.interpolation=Interpolation::Hold;}
        c.keys.entry(f).or_insert(k);*frame=f.frame().min(frames);keys=vec![(selected.clone(),f)];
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
                let dx=(q.x-d.from.x)*span/r.width();
                let dy=if d.kind==3||ui.input(|i|i.modifiers.alt){0.}else{val(q.y)-val(d.from.y)};
                if let Some(by)=retime(l,&mut keys,&d.source,dx,dy,bands){*frame=(d.key.1.get()+by).round().clamp(1.,frames as f32) as u32;}
            }
            1|2 if !locked && !protected(bands,d.key.1.get())=>{
                if let Some(c)=l.scalar_channels.get_mut(&d.key.0){
                    let f=d.key.1;
                    let prev=c.keys.range(..f).next_back().map_or(1.,|(&n,_)|n.get());
                    let next=c.keys.range((std::ops::Bound::Excluded(f),std::ops::Bound::Unbounded)).next().map_or(frames as f32,|(&n,_)|n.get());
                    if let Some(k)=c.keys.get_mut(&f){
                        let dx=(q.x-pt(f.get(),k.value).x)*span/r.width();
                        let dx=if d.kind==1{dx.clamp(prev-f.get(),0.)}else{dx.clamp(0.,(next-f.get()).max(0.))};
                        let dy=val(q.y)-k.value;
                        if ui.input(|i|i.modifiers.ctrl){k.split=true;}
                        if d.kind==1{k.incoming=[dx,dy];}else{k.outgoing=[dx,dy];}
                        if !k.split{align(k,d.kind);}
                    }
                }
            }
            _=>{}
        }
    }
    if !ui.input(|i|i.pointer.primary_down()){drag=None;}
    ui.data_mut(|d|d.insert_temp(egui::Id::unique("scenic_graph_focus"),res.id));
    if shortcuts{
        if res.has_focus(){ui.memory_mut(|m|m.set_focus_lock_filter(res.id,egui::EventFilter{horizontal_arrows:true,..Default::default()}));}
        let mut dx=0;
        ui.input_mut(|i|{
            if i.consume_key(egui::Modifiers::COMMAND,egui::Key::A){
                keys.clear();
                for n in edits{if let Some(c)=l.scalar_channels.get(n){keys.extend(c.keys.times().map(|t|(n.clone(),*t)));}}
            }
            for (k,a) in [(egui::Key::C,1),(egui::Key::X,2),(egui::Key::V,3)]{if i.consume_key(egui::Modifiers::COMMAND,k){action=a;}}
            for e in &i.events {match e{egui::Event::Copy=>action=1,egui::Event::Cut=>action=2,egui::Event::Paste(_)=>action=3,_=>{}}}
            if i.consume_key(egui::Modifiers::NONE,egui::Key::Delete){action=4;}
            for (m,amount) in [(egui::Modifiers::SHIFT,10),(egui::Modifiers::NONE,1)]{
                if i.consume_key(m,egui::Key::ArrowLeft){dx-=amount;}
                if i.consume_key(m,egui::Key::ArrowRight){dx+=amount;}
            }
        });
        if !locked && dx!=0 && !keys.is_empty(){
            let source=snapshot(l,&keys);let by=retime(l,&mut keys,&source,dx as f32,0.,bands).unwrap_or(0.);
            *frame=(*frame as f32+by).round().clamp(1.,frames as f32) as u32;
        }
    }
    if (action==1||action==2)&&!keys.is_empty(){
        let clip=snapshot(l,&keys);ui.data_mut(|d|d.insert_temp(clip_id,clip));
    }
    if !locked && (action==2||action==4){let free=keys.iter().filter(|(_,t)|!protected(bands,t.get())).cloned().collect::<Picks>();for (name,time) in &free {if let Some(c)=l.scalar_channels.get_mut(name){c.delete_key(time);}}keys.retain(|(_,t)|protected(bands,t.get()));}
    if !locked && action==3 && let Some(clip)=ui.data(|d|d.get_temp::<Clip>(clip_id)){
        let first=clip.iter().map(|k|k.1).min().unwrap_or(Time::new(1.));
        let single=clip.iter().all(|k|k.0==clip[0].0);
        keys.clear();
        for (mut n,f,k) in clip{
            if single && choices.is_none_or(|m|m.contains_key(&n)==m.contains_key(selected.as_str())) && l.scalar_channels.get(&n).is_some_and(|c|c.discrete)==l.scalar_channels.get(selected).is_some_and(|c|c.discrete){n=selected.clone();}
            let at=Time::new(*frame as f32+(f.get()-first.get()));
            if protected(bands,at.get()) || !edits.contains(&n) || !values.iter().any(|(a,_)|a==&n){continue}
            if let Some(options)=choices{
                if options.get(&n).is_some_and(|items|!items.iter().any(|(v,_)|*v as f32==k.value)){continue}
                if l.scalar_channels.get(&n).and_then(|c|c.sample_at(at.get())).or_else(||l.defaults.get(&n).copied())==Some(k.value){continue}
            }
            let c=l.scalar_channels.entry(n.clone()).or_default();
            c.keys.insert(at,k);keys.push((n,at));
        }
    }
    ui.data_mut(|d|{
        d.insert_temp(kid,keys);

        if let Some(v)=drag{d.insert_temp(id.with("drag"),v);}else{d.remove::<Drag>(id.with("drag"));}
    });
}

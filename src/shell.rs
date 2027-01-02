use super::*;
use std::time::{Instant,Duration};

/// Shared editable frame rate control for application timelines.
pub fn fps_control(ui:&mut Ui,rate:&mut f64)->egui::Response{
    ui.add(crate::numeric_drag::DragValue::new(rate).speed(0.001).max_decimals(3).range(1.0..=240.0).suffix(" fps"))
}

#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Mode {Sdi,Mdi}
pub struct Tool {pub id:String,pub label:String,pub icon:String}
pub struct Stage {
    pub painter:egui::Painter,
    pub response:egui::Response,
    pub rect:Rect,
    pub scale:f32,
}
impl Stage {
    pub fn screen(&self,p:Pos2)->Pos2{self.rect.min+p.to_vec2()*self.scale}
    pub fn world(&self,p:Pos2)->Pos2{((p-self.rect.min)/self.scale).to_pos2()}
}
pub struct PropertyPane<'a>{pub ui:&'a mut Ui}
impl PropertyPane<'_>{
    pub fn section(&mut self,id:&str,title:&str,body:impl FnOnce(&mut Ui)){
        theme::section(self.ui,id,theme::Section::Rule,title,None,body);
    }
    pub fn row(&mut self,title:&str,body:impl FnOnce(&mut Ui)){theme::row(self.ui,title,body);}
}
pub trait Extension<D>{
    fn new_layer(&mut self)->D;
    fn curve_names(&self,_layer:&Layer<D>,_frame:u32)->motion_editor::CurveNames{Default::default()}
    fn properties(&mut self,_pane:&mut PropertyPane<'_>,_layer:&mut Layer<D>,_frame:u32){}
    fn stage(&mut self,stage:&Stage,scene:&mut Scene<D>,layer:&mut usize,frame:u32,tool:&str);
    fn menu(&mut self,_ui:&mut Ui,_workspace:&mut Workspace<D>){}
    fn close(&mut self,_doc:&Document<D>)->bool{true}
}
pub struct Tab<D>{
    pub document:Document<D>,
    pub scene:usize,pub layer:usize,pub frame:u32,
    pub tool:String,pub zoom:f32,pub pan:egui::Vec2,
    pub motion:bool,pub looping:bool,
    id:u64,clock:Option<(Instant,u32)>,cell:f32,
}
/// Animation controls exposed by a host application.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum TweenPolicy { #[default] MotionOnly, ClassicAndMotion }
pub struct Workspace<D>{
    mode:Mode,tabs:Vec<Tab<D>>,active:usize,next:u64,dock:Option<f32>,
    pub tools:Vec<Tool>,pub motion_editor:bool,pub timing_regions:bool,pub tween_policy:TweenPolicy,
}
impl<D> Workspace<D>{
    pub fn new(mode:Mode)->Self{
        Self{mode,tabs:vec![],active:0,next:0,dock:None,tools:vec![],motion_editor:false,timing_regions:false,tween_policy:TweenPolicy::MotionOnly}
    }
    pub fn active_index(&self)->usize{self.active}
    pub fn activate(&mut self,index:usize)->bool{
        if index>=self.tabs.len(){return false}
        self.active=index;
        true
    }
    pub fn active(&mut self)->Option<&mut Tab<D>>{self.tabs.get_mut(self.active)}
    pub fn documents(&self)->impl Iterator<Item=&Document<D>>{self.tabs.iter().map(|t|&t.document)}
    pub fn open(&mut self,document:Document<D>)->Result<(),Document<D>>{
        if self.mode==Mode::Sdi && !self.tabs.is_empty(){return Err(document)}
        self.next+=1;
        self.active=self.tabs.len();
        self.tabs.push(Tab{document,scene:0,layer:0,frame:1,tool:"select".into(),zoom:1.,pan:egui::Vec2::ZERO,
            motion:false,looping:true,id:self.next,clock:None,cell:14.});
        Ok(())
    }
    pub fn close_active(&mut self)->Option<Document<D>>{
        if self.tabs.is_empty(){return None}
        let t=self.tabs.remove(self.active);
        self.active=self.active.min(self.tabs.len().saturating_sub(1));
        Some(t.document)
    }
    pub fn add_tool(&mut self,id:&str,label:&str,icon:&str){
        if id=="select" {return}
        self.tools.retain(|t|t.id!=id);
        self.tools.push(Tool{id:id.into(),label:label.into(),icon:icon.into()});
    }
}
impl<D:Clone> Workspace<D>{
    pub fn show(&mut self,ui:&mut Ui,host:&mut impl Extension<D>){

        egui::Panel::top("scenic.menu").frame(egui::Frame::NONE.fill(T.chrome)).show(ui,|ui|{
            egui::MenuBar::new().ui(ui,|ui|{ui.add_space(7.);host.menu(ui,self);});
        });
        let previous=self.active;
        let mut switched=false;
        egui::Panel::top("scenic.tabs").frame(egui::Frame::NONE.fill(T.chrome)).show(ui,|ui|{
            egui::ScrollArea::horizontal().show(ui,|ui|ui.horizontal(|ui|{
                let mut close=None;
                for (i,t) in self.tabs.iter().enumerate(){
                    let (rect,r)=ui.allocate_exact_size(vec2(148.,30.),Sense::click());
                    let p=ui.painter();
                    if i==self.active || r.hovered(){p.rect_filled(rect,0.,T.panel);}
                    if i==self.active{p.line_segment([rect.left_top(),rect.right_top()],Stroke::new(3.,T.selection));}
                    let end=rect.right()-24.;
                    p.with_clip_rect(ui.clip_rect().intersect(Rect::from_min_max(rect.min,pos2(end,rect.bottom()))))
                        .text(rect.left_center()+vec2(9.,0.),egui::Align2::LEFT_CENTER,&t.document.title,egui::FontId::proportional(13.),T.text);
                    p.text(rect.right_center()-vec2(13.,0.),egui::Align2::CENTER_CENTER,"×",egui::FontId::proportional(16.),T.text_dim);
                    if r.clicked(){
                        switched=i!=previous;self.active=i;
                        if r.interact_pointer_pos().is_some_and(|q|q.x>=end)&&host.close(&t.document){close=Some(i);}
                    }
                }
                if close.is_some(){let _=self.close_active();switched=true;}
            }));
        });
        // The host binds its editing state in menu(). Never edit another
        // document with the previous tab's selection or command queue.
        if switched {ui.ctx().request_repaint();return}
        let Some(t)=self.tabs.get_mut(self.active) else{return};
        let doc=&mut t.document;
        if doc.scenes.is_empty(){doc.scenes.push(Scene::new("Scene_1",host.new_layer()));}
        t.scene=t.scene.min(doc.scenes.len()-1);
        let old=t.scene;
        let tools=&self.tools;
        egui::Panel::left("scenic.tools").exact_size(48.).resizable(false).show(ui,|ui|{
            egui::ScrollArea::vertical().show(ui,|ui|{
                if tool_button(ui,"mouse-pointer-2","Select (V)",t.tool=="select"){t.tool="select".into();}
                for tool in tools{if tool_button(ui,&tool.icon,&tool.label,t.tool==tool.id){t.tool.clone_from(&tool.id);}}
                ui.separator();
                if tool_button(ui,"zoom-in","Fit stage",false){t.zoom=1.;t.pan=egui::Vec2::ZERO;}
            });
        });
        // Reserve the inspector before splitting the remaining space. Its contents
        // cannot change either the stage rectangle or the lower dock height.
        let mut inspector=None;
        let limit=(ui.available_width()-450.).clamp(255.,620.);
        egui::Panel::right("scenic.properties").default_size(350.).size_range(255.0..=limit).resizable(true).show(ui,|ui|{
            let rect=ui.available_rect_before_wrap();inspector=Some(pane(ui,"properties_body",rect));
            ui.allocate_space(rect.size());
        });
        let (area,_)=ui.allocate_exact_size(ui.available_size().max(egui::Vec2::ZERO),Sense::hover());
        let height=area.height();
        let gap=6_f32.min(height);
        let max=(height-gap-100.).max(height*0.48).min(height-gap).max(0.);
        let min=205_f32.min(max);
        let mut h=self.dock.unwrap_or((height*0.58).min(465.)).clamp(min,max);
        let bar=Rect::from_min_size(pos2(area.left(),area.bottom()-h-gap),vec2(area.width(),gap));
        let drag=ui.interact(bar,ui.scope_id().with("dock_split"),Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeVertical);
        if drag.dragged(){h=(h-ui.input(|i|i.pointer.delta().y)).clamp(min,max);self.dock=Some(h);}
        let y=area.bottom()-h;
        ui.painter().rect_filled(Rect::from_min_max(pos2(area.left(),y-gap),area.right_bottom()),0.,T.panel);
        ui.painter().hline(area.x_range(),y-gap/2.,Stroke::new(1.,if drag.hovered()||drag.dragged(){T.selection}else{T.separator}));
        let mut lower=pane(ui,"dock",Rect::from_min_max(pos2(area.left(),y),area.max).shrink2(vec2(7.,3.)));
        let mut upper=pane(ui,"stage",Rect::from_min_max(area.min,pos2(area.right(),y-gap)));
        let Some(mut right)=inspector else{return};
        let timed=doc.fps.is_some();
        if !timed || !self.motion_editor{t.motion=false;}
        let tint=doc.scenes[t.scene].layers.get(t.layer).and_then(|l|l.header_color);
        let region_id=egui::Id::unique(("workspace_regions",t.id));
        animation_header(&mut lower,tint,|ui|ui.horizontal(|ui|{
            ui.selectable_value(&mut t.motion,false,if timed{"Timeline"}else{"Layers"});
            if timed && self.motion_editor{ui.selectable_value(&mut t.motion,true,"Motion Editor");}
            if timed && self.timing_regions{ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|regions::button(ui,region_id));}
        }));
        animation_transport(&mut lower,|ui|{
            egui::ComboBox::from_id_salt("scene").width(100.).selected_text(&doc.scenes[t.scene].name).show_ui(ui,|ui|{
                for (i,s) in doc.scenes.iter().enumerate(){ui.selectable_value(&mut t.scene,i,&s.name);}
            });
            if ui.button("+ Scene").clicked(){
                t.scene=doc.scenes.len();
                let name=scenic::unique_name("Scene_1",|n|doc.scenes.iter().any(|s|s.name==n));
                doc.scenes.push(Scene::new(name,host.new_layer()));
            }
            if ui.add_enabled(doc.scenes.len()>1,egui::Button::new("− Scene")).clicked(){
                doc.scenes.remove(t.scene);t.scene=t.scene.saturating_sub(1);t.layer=0;t.frame=1;t.clock=None;
            }

            if old!=t.scene{t.layer=0;t.frame=1;t.clock=None;}
            let scene=&mut doc.scenes[t.scene];
            if scene.layers.is_empty(){scene.layers.push(Layer::new("Layer_1",host.new_layer()));}
            t.layer=t.layer.min(scene.layers.len()-1);
            scene.frames=scene.frames.max(1);
            ui.separator();
            if let Some(rate)=doc.fps.map(|v|v.max(1.)){
                t.frame=t.frame.clamp(1,scene.frames);
                let mut prev=t.frame;
                if icons::button(ui,"chevrons-left","First frame",false){t.frame=1;}
                if icons::button(ui,"chevron-left","Previous frame",false){t.frame=t.frame.saturating_sub(1).max(1);}
                let graph_focused=t.motion && ui.data(|d|d.get_temp::<egui::Id>(egui::Id::unique("scenic_graph_focus"))).is_some_and(|id|ui.memory(|m|m.has_focus(id)));
                let space=ui.is_enabled() && (graph_focused || !ui.ctx().egui_wants_keyboard_input()) && ui.input_mut(|i|{
                    let pressed=i.events.iter().any(|e|matches!(e,egui::Event::Key{key:egui::Key::Space,pressed:true,repeat:false,modifiers,..} if *modifiers==egui::Modifiers::NONE));
                    pressed && i.consume_key(egui::Modifiers::NONE,egui::Key::Space)
                });
                if icons::button(ui,if t.clock.is_some(){"pause"}else{"play"},"Play / Pause (Space)",false)||space{
                    if t.clock.is_some(){t.clock=None;}else{
                        if t.frame==scene.frames{t.frame=1;}
                        prev=t.frame;t.clock=Some((Instant::now(),t.frame));ui.ctx().request_repaint();
                    }
                }
                if icons::button(ui,"chevron-right","Next frame",false){t.frame=t.frame.saturating_add(1).min(scene.frames);}
                if icons::button(ui,"chevrons-right","Last frame",false){t.frame=scene.frames;}
                if icons::button(ui,"rotate-cw","Loop",t.looping){t.looping=!t.looping;}
                ui.separator();
                if prev!=t.frame{t.clock=None;}
                let rate_text=format!("{rate:.3}");
                ui.label(format!("{} fps   {:.2} s",rate_text.trim_end_matches('0').trim_end_matches('.'),(t.frame-1) as f32/rate as f32));
            }
            ui.separator();
            let l=&mut scene.layers[t.layer];
            if timed && self.tween_policy==TweenPolicy::ClassicAndMotion {
                ui.add_enabled_ui(!l.locked,|ui|{
                    if (icons::button(ui,"anicraft-insert-keyframe","Insert keyframe (F6)",false)||(ui.is_enabled()&&!ui.ctx().egui_wants_keyboard_input()&&ui.input(|i|i.key_pressed(egui::Key::F6)&&!i.modifiers.shift))) && let Some(k)=l.held(t.frame).cloned(){l.keys.entry(t.frame).or_insert(k);}
                    let can_delete=t.frame>1 && l.keys.contains_key(&t.frame);
                    let delete=ui.add_enabled_ui(can_delete,|ui|icons::button(ui,"trash","Remove keyframe (Shift+F6)",false)).inner;
                    if can_delete && (delete||(ui.is_enabled()&&!ui.ctx().egui_wants_keyboard_input()&&ui.input(|i|i.key_pressed(egui::Key::F6)&&i.modifiers.shift))){l.keys.remove(&t.frame);}
                    if let Some((_,key))=l.keys.range_mut(..=t.frame).next_back(){motion_editor::mode(ui,&mut key.tween,&mut key.motion);}
                });
            }
            if timed {crate::motion::auto_key_button(ui);}
            ui.label(&l.name);
            if icons::button(ui,if l.locked{"lock"}else{"lock-open"},"Lock layer",l.locked){l.locked=!l.locked;}
            if t.motion{
                let id=egui::Id::unique(("workspace_motion_filter",t.id,t.scene,t.layer));
                motion_editor::set_curve_names(ui,id,host.curve_names(l,t.frame));
                motion_editor::channel_menu(ui,id,&l.animation,t.frame);
            }
        });
        let scene_names:Vec<_>=doc.scenes.iter().enumerate().filter(|(i,_)|*i!=t.scene).map(|(_,s)|s.name.clone()).collect();
        let scene=&mut doc.scenes[t.scene];
        if scene.layers.is_empty(){scene.layers.push(Layer::new("Layer_1",host.new_layer()));}
        t.layer=t.layer.min(scene.layers.len()-1);
        scene.frames=scene.frames.max(1);
        let fps=doc.fps.map(|v|v.max(1.));
        t.frame=t.frame.clamp(1,if fps.is_some(){scene.frames}else{1});
        if fps.is_none(){t.clock=None;}
        if let (Some(rate),Some((start,first)))=(fps,t.clock){
            let f=u64::from(first.saturating_sub(1))+(start.elapsed().as_secs_f64()*rate) as u64;
            if !t.looping && f>=u64::from(scene.frames){t.frame=scene.frames;t.clock=None;}
            else {t.frame=(f%u64::from(scene.frames)) as u32+1;ui.ctx().request_repaint_after(Duration::from_secs_f64(1./rate));}
        }
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i|!i.modifiers.command && i.key_pressed(egui::Key::V)){t.tool="select".into();}
        {
            let ui=&mut right;
            ui.add_space(6.);
            let label=ui.label("Properties");
            ui.painter().hline(label.rect.x_range(),label.rect.bottom()+3.,Stroke::new(2.,T.selection));
            ui.add_space(9.);
            ui.separator();
            egui::ScrollArea::vertical().show(ui,|ui|{
                ui.push_id((t.id,t.scene,t.layer),|ui|{
                    theme::section(ui,"document",theme::Section::Rule,"Document",None,|ui|{
                        theme::row(ui,"Scene",|ui|{identifier_edit(ui,&mut scene.name,&scene_names);});
                        theme::row(ui,"Size",|ui|{for (v,label) in doc.size.iter_mut().zip(["W ","H "]){ui.add(crate::numeric_drag::DragValue::new(v).prefix(label).range(1..=100000));}});
                        if let Some(rate)=&mut doc.fps{
                            theme::row(ui,"FPS",|ui|{if ui.add(crate::numeric_drag::DragValue::new(rate).speed(0.001).max_decimals(3).range(1.0..=240.0)).changed(){t.clock=None;}});
                            theme::row(ui,"Length",|ui|{ui.add(crate::numeric_drag::DragValue::new(&mut scene.frames).range(1..=100000));});
                            t.frame=t.frame.min(scene.frames);
                        }
                    });
                    let layer_names:Vec<_>=scene.layers.iter().enumerate().filter(|(i,_)|*i!=t.layer).map(|(_,l)|l.name.clone()).collect();
                    let layer=&mut scene.layers[t.layer];
                    let classic_key=self.tween_policy==TweenPolicy::ClassicAndMotion && layer.keys.get(&t.frame).is_some_and(|k|k.tween && k.motion.is_none());
                    let title=if classic_key {format!("● Layer : {}",layer.name)}else{format!("Layer : {}",layer.name)};
                    theme::section(ui,"layer",theme::Section::Rule,&title,None,|ui|{
                        ui.horizontal(|ui|{
                            ui.spacing_mut().item_spacing.x=3.;
                            ui.spacing_mut().text_edit_width=(ui.available_width()-110.).max(50.);
                            identifier_edit(ui,&mut layer.name,&layer_names);
                            let mut tint=layer.header_color.unwrap_or([128,128,128]);
                            if ui.color_edit_button_srgb(&mut tint).changed(){layer.header_color=Some(tint);}
                            if icons::button(ui,if layer.visible{"eye"}else{"eye-off"},"Visibility",layer.visible){layer.visible=!layer.visible;}
                            if icons::button(ui,if layer.locked{"lock"}else{"lock-open"},"Lock",layer.locked){layer.locked=!layer.locked;}
                        });
                    });
                    ui.add_enabled_ui(!layer.locked,|ui|host.properties(&mut PropertyPane{ui},layer,t.frame));
                });
            });
        }
        let prev=t.frame;
        let body=lower.available_rect_before_wrap();
        let mut split=if timed && self.timing_regions{regions::split(&mut lower,region_id,body)}else{None};
        if let Some((_,panel))=&mut split{regions::edit(panel,&mut scene.regions,t.frame,scene.frames);}
        let lower=match &mut split{Some((content,_))=>content,None=>&mut lower};
        let bands=regions::bands(&scene.regions,scene.frames);
        lower.push_id((t.id,t.scene),|ui|{
            if t.motion{
                motion_editor::set_curve_names(ui,egui::Id::unique(("workspace_motion_filter",t.id,t.scene,t.layer)),host.curve_names(&scene.layers[t.layer],t.frame));
                ui.push_id(t.layer,|ui|motion_editor::show_workspace_regions(ui,&mut scene.layers[t.layer],&mut t.frame,scene.frames,egui::Id::unique(("workspace_motion_filter",t.id,t.scene,t.layer)),&bands));
            }else{
                let rect=ui.available_rect_before_wrap();
                let mut body=pane(ui,"tracks",rect);
                let mut tools=pane(ui,"track_actions",Rect::from_min_size(rect.min,vec2(rect.width().min(160.),28.)));
                tools.horizontal(|ui|{
                    ui.spacing_mut().item_spacing.x=2.;
                    if icons::button(ui,"plus","New layer",false){
                        t.layer=scene.layers.len();let name=scenic::unique_name("Layer_1",|n|scene.layers.iter().any(|l|l.name==n));scene.layers.push(Layer::new(name,host.new_layer()));
                    }
                    if icons::button(ui,"trash","Delete layer",false)&&scene.layers.len()>1&&!scene.layers[t.layer].locked{
                        scene.layers.remove(t.layer);t.layer=t.layer.min(scene.layers.len()-1);
                    }
                    if icons::button(ui,"up","Move layer up",false)&&t.layer>0{scene.layers.swap(t.layer,t.layer-1);t.layer-=1;}
                    if icons::button(ui,"chevron-down","Move layer down",false)&&t.layer+1<scene.layers.len(){scene.layers.swap(t.layer,t.layer+1);t.layer+=1;}
                    timeline_body(&mut body,scene,&mut t.layer,&mut t.frame,&mut t.cell,timed,true);
                });
            }
        });
        if t.frame!=prev{t.clock=None;}
        if let Some(stage)=stage(&mut upper,doc.size,&mut t.pan,&mut t.zoom){host.stage(&stage,scene,&mut t.layer,t.frame,&t.tool);if self.timing_regions{regions::stage_marks(&stage.painter,stage.rect,&scene.regions,t.frame);}}
    }
}

fn pane(ui:&mut Ui,id:&str,rect:Rect)->Ui{
    let rect=Rect::from_min_size(rect.min,rect.size().max(egui::Vec2::ZERO));
    let mut child=ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(ui.clip_rect().intersect(rect));
    child
}
fn tool_button(ui:&mut Ui,name:&str,label:&str,active:bool)->bool{
    let (r,response)=ui.allocate_exact_size(vec2(34.,36.),Sense::click());
    if active||response.hovered(){ui.painter().rect_filled(r,3.,if active{T.active}else{T.hover});}
    icons::draw(ui.painter(),Rect::from_center_size(r.center(),vec2(18.,18.)),name,T.text);
    response.on_hover_text(label).clicked()
}
pub fn stage(ui:&mut Ui,size:[u32;2],pan:&mut egui::Vec2,zoom:&mut f32)->Option<Stage>{
    let size=vec2(size[0].max(1) as f32,size[1].max(1) as f32);
        let (r,p)=ui.allocate_painter(ui.available_size().max(egui::Vec2::ZERO),Sense::click_and_drag());
        let p=p.with_clip_rect(r.rect.intersect(ui.clip_rect()));
        let fit=(r.rect.width()/size.x).min(r.rect.height()/size.y)*0.93;
        let center=r.rect.center();
        if r.dragged_by(egui::PointerButton::Middle) {*pan+=ui.input(|i|i.pointer.delta());}
        if let Some(pt)=r.hover_pos(){
            let old=*zoom;
            *zoom=(old*(ui.input(|i|i.smooth_scroll_delta.y)*0.002).exp()).clamp(0.1,20.);
            *pan+=(pt-center-(*pan))*(1.-(*zoom)/old);
        }
        let z=fit * *zoom;
        if z<=0. {return None}
        let origin=center+(*pan)-size*(z*0.5);
        p.rect_filled(r.rect,0.,T.pasteboard);
        let stage=Rect::from_min_size(origin,size*z);
        p.rect_filled(stage.translate(vec2(3.,4.)),0.,T.stage_shadow);
        p.rect_filled(stage,0.,C::from_rgb(105,89,89));
        p.rect_stroke(stage,0.,Stroke::new(1.,T.stage_edge),egui::StrokeKind::Inside);
        p.text(r.rect.right_bottom()-vec2(6.,5.),egui::Align2::RIGHT_BOTTOM,format!("{:.0}%",z*100.),theme::font(theme::Type::Caption),T.text_dim);
    Some(Stage{painter:p,response:r,rect:stage,scale:z})
}

pub fn timeline<D>(ui:&mut Ui,s:&mut Scene<D>,active:&mut usize,frame:&mut u32,cell:f32,timed:bool){
    let id=ui.scope_id().with("timeline_zoom");
    let mut zoom=ui.data(|d|d.get_temp::<f32>(id)).unwrap_or(cell);
    timeline_body(ui,s,active,frame,&mut zoom,timed,false);
    ui.data_mut(|d|d.insert_temp(id,zoom));
}

/// Optional host-owned motion tracks. No structural keys are generated.
#[derive(Default)]
pub struct MotionTracks {
    pub bands:Vec<crate::motion_editor::Band>,
    pub times:Vec<std::collections::BTreeSet<u32>>,
    pub depth:Vec<usize>,
    pub derived:Vec<bool>,
    pub expanded:Vec<Option<bool>>,
    pub toggle:Option<usize>,
    pub reorder:Option<(usize,usize)>,
    pub retime:Option<(usize,u32,u32)>,
    pub reveal:bool,
}

/// The host places track actions in the left side of the ruler.
pub fn motion_timeline<D>(ui:&mut Ui,_tools:&mut Ui,s:&mut Scene<D>,active:&mut usize,frame:&mut u32,cell:&mut f32,tracks:&mut MotionTracks){
    timeline_impl(ui,s,active,frame,cell,true,true,Some(tracks),None);
}

fn timeline_body<D>(ui:&mut Ui,s:&mut Scene<D>,active:&mut usize,frame:&mut u32,cell:&mut f32,timed:bool,tools:bool){
    timeline_impl(ui,s,active,frame,cell,timed,tools,None,None);
}

fn timeline_impl<D>(ui:&mut Ui,s:&mut Scene<D>,active:&mut usize,frame:&mut u32,cell:&mut f32,timed:bool,tools:bool,mut motion:Option<&mut MotionTracks>,mut mixed:Option<&mut MixedTimeline>){
    let count=s.frames.max(1);
    let zoom=cell;
    let mut cell=(*zoom).clamp(0.0001,96.);
    let key=ui.scope_id().with("scroll");
    let mut offset=ui.data(|d|d.get_temp::<egui::Vec2>(key)).unwrap_or_default();
    let size=ui.available_size().max(egui::Vec2::ZERO);
    if size.y<30.||size.x<80.{return}
    let row=28.;
    let header_h=if tools{28.}else if timed{24.}else{0.};
    let total=s.layers.len() as f32*row;
    let viewport=size.y-header_h;
    let max_y=(total-viewport).max(0.);
    let gutter=if max_y>0.{12.}else{0.};
    let size=vec2(size.x-gutter,size.y);
    let mut left=if timed{(size.x*0.35).clamp(160.,285.).min(size.x-1.)}else{size.x};
    if mixed.is_some() {
        let handle=key.with("column_width");
        let max=(size.x-54.).max(1.);
        let min=s.layers.iter().enumerate().map(|(i,l)|{
            let depth=motion.as_ref().and_then(|t|t.depth.get(i)).copied().unwrap_or(0);
            ui.painter().layout_no_wrap(l.name.clone(),egui::FontId::proportional(13.),T.text).size().x+112.+depth as f32*12.
        }).fold(155_f32,f32::max).min(max);
        left=ui.data(|d|d.get_temp::<f32>(handle)).unwrap_or(left).clamp(min,max);
    }
    let width=size.x-left;
    let (rect,_)=ui.allocate_exact_size(size,Sense::hover());
    let split=rect.left()+left;
    let top=rect.top()+header_h;
    // Keep the action buttons out of the track drag and scrubbing hit areas.
    let rows_hit=ui.interact(Rect::from_min_max(pos2(rect.left(),top),rect.max),key.with("rows"),Sense::click_and_drag());
    let r=if timed{
        let ruler_hit=ui.interact(Rect::from_min_max(pos2(split,rect.top()),pos2(rect.right(),top)),key.with("ruler"),Sense::click_and_drag());
        if ruler_hit.is_pointer_button_down_on() || ruler_hit.drag_stopped() || ruler_hit.clicked() || (ruler_hit.hovered() && !rows_hit.dragged() && !rows_hit.drag_stopped()){ruler_hit}else{rows_hit}
    }else{rows_hit};
    if mixed.is_some(){
        let handle=key.with("column_width");
        let hit=Rect::from_min_max(pos2(split-3.,rect.top()),pos2(split+3.,rect.bottom()));
        let drag=ui.interact(hit,handle,Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if drag.dragged() && let Some(pt)=drag.interact_pointer_pos(){
            ui.data_mut(|d|d.insert_temp(handle,pt.x-rect.left()));
        }
    }
    if motion.as_ref().is_some_and(|t|t.reveal){offset.y=max_y;}
    let fit=timed && ui.is_enabled() && !ui.ctx().egui_wants_keyboard_input() &&
        ui.input_mut(|i|i.consume_key(egui::Modifiers::NONE,egui::Key::Home)||i.consume_key(egui::Modifiers::NONE,egui::Key::F));
    if fit{
        cell=((width-16.).max(1.)/count as f32).clamp(0.0001,96.);
        offset.x=(cell*count as f32-width)*0.5;
    }else if let Some(q)=r.hover_pos(){
        let wheel=ui.input(|i|i.smooth_scroll_delta);
        let ctrl=ui.input(|i|i.modifiers.ctrl);
        if !timed || (!ctrl && !ui.input(|i|i.modifiers.alt)){
            offset.y-=wheel.y+wheel.x;
        }else if ctrl{
            let delta=ui.input(|i|i.events.iter().map(|e|match e{
                egui::Event::MouseWheel{delta,unit,..}=>{
                    let scale=match unit{egui::MouseWheelUnit::Point=>1.,egui::MouseWheelUnit::Line=>32.,_=>width};
                    (delta.y+delta.x)*scale
                },_=>0.
            }).sum::<f32>());
            offset.x-=delta;
        }else{
            let anchor=(q.x-split).clamp(0.,width);
            let next=(cell*(wheel.y*0.006).clamp(-2.,2.).exp()).clamp(0.0001,96.);
            offset.x=(offset.x+anchor)*(next/cell)-anchor-wheel.x;
            cell=next;
        }
    }
    *zoom=cell;
    offset.y=offset.y.clamp(0.,max_y);
    if max_y>0. {
        let track=Rect::from_min_size(pos2(rect.right()+2.,top),vec2(8.,viewport));
        let response=ui.interact(track.expand2(vec2(2.,0.)),key.with("vertical"),Sense::click_and_drag());
        let h=(viewport*viewport/total).max(18.).min(viewport*0.90);
        let travel=viewport-h;
        let start=top+travel*offset.y/max_y;
        let grip=key.with("vertical_grip");
        if response.is_pointer_button_down_on() && let Some(q)=response.interact_pointer_pos(){
            let press=ui.input(|i|i.pointer.press_origin()).unwrap_or(q);
            if ui.input(|i|i.pointer.any_pressed()) || response.drag_started(){
                let anchor=if (start..=start+h).contains(&press.y){press.y-start}else{h*0.5};
                ui.data_mut(|d|d.insert_temp(grip,anchor));
            }
            let anchor=ui.data(|d|d.get_temp::<f32>(grip)).unwrap_or(h*0.5);
            offset.y=((q.y-top-anchor)/travel).clamp(0.,1.)*max_y;
        }
        let thumb=Rect::from_min_size(pos2(track.left(),top+travel*offset.y/max_y),vec2(track.width(),h));
        ui.painter().rect_filled(track,3.,T.header);
        ui.painter().rect_filled(thumb,3.,if response.hovered()||response.dragged(){T.text}else{T.text_dim});
    }
    if timed && ui.data(|d|d.get_temp::<u32>(key.with("last")))!=Some(*frame){
        let x=(*frame as f32-0.5)*cell;
        if !fit && (x<offset.x || x>offset.x+width){offset.x=x-width*0.25;}
        ui.data_mut(|d|d.insert_temp(key.with("last"),*frame));
    }
    ui.data_mut(|d|d.insert_temp(key,offset));
    let x=|f:u32|split+(f as f32-0.5)*cell-offset.x;
    let at=|px:f32|(((px-split+offset.x)/cell).floor().max(0.) as u32).saturating_add(1).min(count);
    if let Some(g)=mixed.as_deref_mut(){
        g.split=split;
        g.origin=split-offset.x;
    }
    let lo=at(split);let hi=at(rect.right());
    let rename_key=key.with("layer_rename");
    let mut rename=ui.data(|d|d.get_temp::<(usize,String)>(rename_key));
    if rename.as_ref().is_some_and(|(i,_)|*i>=s.layers.len()){rename=None;}
    let mut begin_rename=false;
    if rename.is_none() && r.double_clicked() && let Some(q)=r.interact_pointer_pos(){
        if q.x>=rect.left()+26. && q.x<split-78. && q.y>=top{
            let i=((q.y-top+offset.y)/row) as usize;
            if !motion.as_ref().is_some_and(|t|t.derived.get(i)==Some(&true)) && let Some(l)=s.layers.get(i){*active=i;rename=Some((i,l.name.clone()));begin_rename=true;}
        }
    }
    let notes=key.with("motion_drag");
    let mut note=ui.data(|d|d.get_temp::<(usize,u32)>(notes));
    if let Some(t)=motion.as_deref_mut(){
        if r.drag_started() && let Some(q)=ui.input(|i|i.pointer.press_origin()) && q.x>=split && q.y>=top {
            let i=((q.y-top+offset.y)/row) as usize;
            let f=at(q.x);
            if (q.x-x(f)).abs()<=6. && t.times.get(i).is_some_and(|v|v.contains(&f)) && s.layers.get(i).is_some_and(|l|!l.locked){
                note=Some((i,f));
                ui.data_mut(|d|d.insert_temp(notes,(i,f)));
            }
        }
        if let Some((i,f))=note && let Some(q)=r.interact_pointer_pos(){
            let to=at(q.x);
            if r.drag_stopped() && to!=f{t.retime=Some((i,f,to));}
            if r.dragged(){ui.painter_at(rect).vline(x(to),top..=rect.bottom(),Stroke::new(2.,T.selection));}
        }
        if !ui.input(|i|i.pointer.primary_down()){ui.data_mut(|d|d.remove::<(usize,u32)>(notes));}
    }
    let drag_key=key.with("layer_drag");
    let mut moving=ui.data(|d|d.get_temp::<usize>(drag_key));
    if rename.is_none() && r.drag_started_by(egui::PointerButton::Primary){
        let origin=ui.input(|i|i.pointer.press_origin());
        moving=origin.filter(|q|q.x<split-78. && q.y>=top).map(|q|((q.y-top+offset.y)/row) as usize).filter(|&i|i<s.layers.len());
        if let Some(i)=moving{*active=i;ui.data_mut(|d|d.insert_temp(drag_key,i));}
    }
    if let Some(from)=moving{
        if let Some(q)=ui.input(|i|i.pointer.interact_pos()){
            if !s.layers.is_empty(){
                let to=(((q.y-top+offset.y)/row).floor().max(0.) as usize).min(s.layers.len()-1);
                if r.drag_stopped() && from<s.layers.len() && from!=to{
                    if let Some(t)=motion.as_deref_mut(){t.reorder=Some((from,to));}
                    else{let layer=s.layers.remove(from);s.layers.insert(to,layer);*active=to;}
                }else if r.dragged(){
                    let y=top+(to as f32+if to>from{1.}else{0.})*row-offset.y;
                    ui.painter_at(rect).hline(rect.left()..=split,y.clamp(top,rect.bottom()),Stroke::new(2.,T.selection));
                }
            }
        }
        if r.drag_stopped() || !ui.input(|i|i.pointer.primary_down()){ui.data_mut(|d|d.remove::<usize>(drag_key));}
    }else if note.is_none() && rename.is_none() && (r.clicked()||r.dragged()) && let Some(q)=r.interact_pointer_pos(){
        // A scrub owns time for the whole gesture, even across the row headers.
        let origin=ui.input(|i|i.pointer.press_origin()).unwrap_or(q);
        if timed && origin.x>=split {
            *frame=at(q.x.max(split));
            if let Some(g)=mixed.as_deref_mut() && origin.y>=top {
                let i=((origin.y-top+offset.y)/row) as usize;
                if i<s.layers.len(){*active=i;g.cell=Some((i,*frame));g.double_click=r.double_clicked();}
            }
        }else if r.clicked() && q.x<split && q.y>=top{
            let i=((q.y-top+offset.y)/row) as usize;
            if let Some(l)=s.layers.get_mut(i){
                if r.clicked() && let Some(t)=motion.as_deref_mut() && t.expanded.get(i).is_some_and(Option::is_some) && q.x<rect.left()+24.+12.*t.depth.get(i).copied().unwrap_or(0) as f32 {t.toggle=Some(i);}
                else if r.clicked() && q.x<split && q.x>=split-26.{l.locked=!l.locked;}
                else if r.clicked() && q.x<split && q.x>=split-52.{l.visible=!l.visible;}
                else if q.x<split-78.{*active=i;}
            }
        }
    }
    let p=ui.painter_at(rect);

    p.hline(rect.x_range(),top,Stroke::new(1.,C::from_gray(65)));
    let rows=p.with_clip_rect(p.clip_rect().intersect(Rect::from_min_max(pos2(rect.left(),top),rect.max)));
    let tracks=rows.with_clip_rect(rows.clip_rect().intersect(Rect::from_min_max(pos2(split,top),rect.max)));
    let names:Vec<_>=s.layers.iter().map(|l|l.name.clone()).collect();
    for (i,l) in s.layers.iter_mut().enumerate(){
        let y=top+(i as f32+0.5)*row-offset.y;
        if y<top-14.{continue}if y>rect.bottom()+14.{break}
        rows.hline(rect.x_range(),y+14.,Stroke::new(1.,C::from_gray(65)));
        let header=layer_header(l.header_color,i==*active);
        rows.rect_filled(Rect::from_min_max(pos2(rect.left(),y-13.),pos2(split,y+13.)),0.,header);
        rows.rect_filled(Rect::from_min_size(pos2(rect.left(),y-13.),vec2(4.,26.)),0.,T.span);
        let swatch=Rect::from_center_size(pos2(split-65.,y),vec2(18.,18.));
        if swatch.top()>=top && swatch.bottom()<=rect.bottom(){
            let mut tint=l.header_color.unwrap_or([128,128,128]);
            let response=ui.put(swatch,|ui:&mut Ui|{
                ui.spacing_mut().interact_size=vec2(18.,18.);
                ui.color_edit_button_srgb(&mut tint)
            });
            if response.changed(){l.header_color=Some(tint);}
            if response.secondary_clicked(){l.header_color=None;}
            response.on_hover_text("Layer colour · Right click to reset");
        }
        let indent=motion.as_ref().and_then(|t|t.depth.get(i)).copied().unwrap_or(0) as f32*12.;
        let icon=match motion.as_ref().and_then(|t|t.expanded.get(i)).copied().flatten(){
            Some(true)=>"chevron-down",Some(false)=>"chevron-right",None=>"anicraft-layer"
        };
        icons::draw(&rows,Rect::from_center_size(pos2(rect.left()+13.+indent,y),vec2(15.,15.)),icon,T.text);
        for (dx,name) in [(39.,if l.visible{"eye"}else{"eye-off"}),(13.,if l.locked{"lock"}else{"lock-open"})]{
            icons::draw(&rows,Rect::from_center_size(pos2(split-dx,y),vec2(16.,16.)),name,T.text);
        }
        if let Some((index, draft))=rename.as_mut().filter(|(index,_)|*index==i){
            let edit_rect=Rect::from_min_max(pos2(rect.left()+26.,y-11.),pos2(split-79.,y+11.));
            let response=ui.put(edit_rect,egui::TextEdit::singleline(draft).id(key.with(("rename_edit",*index))).desired_width(edit_rect.width()));
            if begin_rename{response.request_focus();}
            let cancel=ui.input(|input|input.key_pressed(egui::Key::Escape));
            let accept=ui.input(|input|input.key_pressed(egui::Key::Enter));
            if cancel || accept || (!begin_rename && response.lost_focus()){
                if !cancel && scenic::is_identifier(draft) && !names.iter().enumerate().any(|(j,n)|j!=i && n==draft){l.name=draft.clone();}
                response.surrender_focus();
                rename=None;
            }
        }else{
            rows.with_clip_rect(rows.clip_rect().intersect(Rect::from_min_max(rect.min,pos2(split-78.,rect.bottom())))).text(pos2(rect.left()+26.+indent,y),egui::Align2::LEFT_CENTER,&l.name,egui::FontId::proportional(13.),T.text);
        }
        if timed{
            if let Some(t)=motion.as_ref(){
                if let Some(g)=mixed.as_deref_mut(){
                    g.rows.push((i,Rect::from_min_max(pos2(rect.left(),(y-14.).max(top)),pos2(rect.right(),(y+14.).min(rect.bottom())))));
                    if let Some(spans)=g.spans.get(i){
                        for span in spans.iter().filter(|a|a.end>lo && a.start<=hi){
                            let color=match span.kind{SpanKind::Exposure=>T.span,SpanKind::Classic=>T.tween_shape,SpanKind::Motion=>T.tween_motion};
                            let a=span.start.max(lo);
                            let b=span.end.min(hi.saturating_add(1));
                            let area=Rect::from_min_max(pos2(x(a)-cell/2.,y-11.),pos2(x(b)-cell/2.,y+11.));
                            tracks.rect_filled(area,0.,if l.visible{color}else{color.gamma_multiply(0.67)});
                            if cell>=3.{for f in a..b{tracks.vline(x(f)-cell/2.,area.y_range(),Stroke::new(1.,C::from_black_alpha(45)));}}
                            let radius=(cell*0.38).clamp(1.,4.);
                            if !matches!(span.kind,SpanKind::Motion) && span.start>=lo{
                                tracks.circle_filled(pos2(x(span.start),y),radius,T.ink);
                            }
                            for &f in &span.properties{
                                if f>=a && f<b{tracks.circle_filled(pos2(x(f),y),radius,T.ink);}
                            }
                        }
                    }
                    if let Some((first,last,a,b))=g.selection && (first..=last).contains(&i) && b>=lo && a<=hi {
                        let area=Rect::from_min_max(pos2(x(a.max(lo))-cell/2.,y-12.),pos2(x(b.min(hi))+cell/2.,y+12.));
                        tracks.rect_stroke(area,0.,Stroke::new(1.5,T.text),egui::StrokeKind::Inside);
                    }
                    continue;
                }
                if let Some(times)=t.times.get(i){
                    let fill=if times.is_empty(){T.span}else{T.tween_motion};
                    tracks.rect_filled(Rect::from_min_max(pos2(x(1)-cell/2.,y-11.),pos2(x(count)+cell/2.,y+11.)),0.,if l.visible{fill}else{fill.gamma_multiply(0.67)});
                    if cell>=3.{for f in lo..=hi{tracks.vline(x(f)-cell/2.,y-11. ..=y+11.,Stroke::new(1.,C::from_black_alpha(45)));}}
                    for &f in times.range(lo..=hi){tracks.circle_filled(pos2(x(f),y),(cell*0.38).clamp(1.,4.),if l.visible{T.ink}else{T.text});}
                }
                continue;
            }
            let start=l.keys.range(..=lo).next_back().map_or(lo,|(&f,_)|f);
            let mut keys=l.keys.range(start..).peekable();
            while let Some((&f,k))=keys.next(){
                if f>hi{break}
                let end=keys.peek().map_or(x(count)+cell/2.,|entry|x(*entry.0)-cell/2.).min(x(count)+cell/2.);
                let fill=if k.tween && k.motion.is_some(){T.tween_motion}else if k.tween{T.tween_shape}else{T.span};
                tracks.rect_filled(Rect::from_min_max(pos2(x(f)-cell/2.,y-11.),pos2(end,y+11.)),0.,if l.visible{fill}else{fill.gamma_multiply(0.67)});
            }
            if cell>=3.{for f in lo..=hi{
                let edge=x(f)-cell/2.;
                tracks.vline(edge,y-11. ..=y+11.,Stroke::new(1.,C::from_black_alpha(45)));
            }}
            for c in l.animation.scalar_channels.values(){
                for &t in c.keys.times(){
                    let f=t.get();
                    if f<lo as f32 || f>hi as f32{continue}
                    let center=pos2(split+(f-0.5)*cell-offset.x,y);
                    let d=(cell*0.35).min(4.);
                    tracks.add(egui::Shape::convex_polygon(vec![center-vec2(d,0.),center-vec2(0.,d),center+vec2(d,0.),center+vec2(0.,d)],T.ink,Stroke::new(1.,T.text)));
                }
            }
            for (&f,k) in l.keys.range(lo..=hi){
                if k.tween && k.motion.is_some(){continue;}
                let radius=(cell*0.38).clamp(1.,4.);
                let center=pos2(x(f),y);
                tracks.circle_filled(center,radius,if l.visible{T.ink}else{T.text});
            }
        }
    }
    if timed{
        let ruler=p.with_clip_rect(p.clip_rect().intersect(Rect::from_min_max(pos2(split,rect.top()),rect.max)));
        let stride=if cell>=8.{5_i64}else{
            let mut n=10_i64;
            while (n as f32)*cell<56.{n*=2;}
            n
        };
        let begin=(offset.x/cell).floor() as i64;
        let end=((offset.x+width)/cell).ceil() as i64+1;
        let minor=if cell>=5.{1}else{stride/5};
        for f in (begin.div_euclid(minor)*minor..=end).step_by(minor as usize){
            let px=split+(f as f32-0.5)*cell-offset.x;
            let major=f%stride==0;
            if major || (f==1 && cell>=25.){
                ruler.text(pos2(px,top-10.),egui::Align2::CENTER_CENTER,f.to_string(),theme::font(theme::Type::Caption),T.text_dim);
            }
            ruler.vline(px,(top-if major{5.}else{2.})..=top,Stroke::new(1.,T.text_dim));
        }
        if let Some(t)=motion.as_ref(){
            crate::motion_editor::paint_bands(&ruler,Rect::from_min_max(pos2(split,rect.top()),pos2(rect.right(),top)),&t.bands,|f|split+(f-0.5)*cell-offset.x,cell*0.5);
        }else{crate::motion_editor::paint_bands(&ruler,Rect::from_min_max(pos2(split,rect.top()),pos2(rect.right(),top)),&regions::bands(&s.regions,s.frames),|f|split+(f-0.5)*cell-offset.x,cell*0.5);}
        let cx=x(*frame);
        ruler.vline(cx,top..=rect.bottom(),Stroke::new(1.5,T.playhead));
        let w=((*frame).to_string().len() as f32*7.+10.).max(22.);
        let center=pos2(cx.max(split+w/2.).min(rect.right()-w/2.),top-12.);
        if cx>=split&&cx<=rect.right(){
            ruler.rect_filled(Rect::from_center_size(center,vec2(w,20.)),3.,T.playhead);
            ruler.text(center,egui::Align2::CENTER_CENTER,frame.to_string(),theme::font(theme::Type::Caption),T.ink);
        }
    }
    if mixed.is_some(){p.vline(split,rect.y_range(),Stroke::new(1.,T.text_dim));}
    ui.data_mut(|d|{if let Some(value)=rename{d.insert_temp(rename_key,value);}else{d.remove::<(usize,String)>(rename_key);}});
}

pub fn layer_header(tint:Option<[u8;3]>,active:bool)->C{
    let base=if active{T.accent_dim}else{T.panel};
    tint.map_or(base,|tint|{
        let mix=|a:u8,b:u8|(0.7*a as f32+0.3*b as f32).round() as u8;
        C::from_rgb(mix(base.r(),tint[0]),mix(base.g(),tint[1]),mix(base.b(),tint[2]))
    })
}

/// Shared animation dock header. Hosts may append navigation and tool rows.
pub fn animation_header<R>(ui:&mut Ui,tint:Option<[u8;3]>,body:impl FnOnce(&mut Ui)->R)->egui::InnerResponse<R>{
    egui::Frame::NONE.fill(layer_header(tint,true)).inner_margin(egui::Margin::symmetric(7,3)).show(ui,|ui|{
        ui.set_width(ui.available_width());
        body(ui)
    })
}

/// Shared transport layout with host-specific controls appended by the caller.
pub fn animation_transport<R>(ui:&mut Ui,body:impl FnOnce(&mut Ui)->R)->R{
    egui::ScrollArea::horizontal().id_salt("animation_transport").show(ui,|ui|{
        ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=3.;body(ui)}).inner
    }).inner
}

/// Edit a name without committing invalid intermediate input.
pub fn identifier_edit(ui:&mut Ui,name:&mut String,others:&[String]) {
    let id=ui.next_auto_id().with("identifier_draft");
    let mut draft=ui.data(|d|d.get_temp::<String>(id)).unwrap_or_else(||name.clone());
    let response=ui.text_edit_singleline(&mut draft);
    let valid=scenic::is_identifier(&draft)&&!others.contains(&draft);
    if response.has_focus(){ui.data_mut(|d|d.insert_temp(id,draft.clone()));}
    if response.lost_focus(){if valid && !ui.input(|i|i.key_pressed(egui::Key::Escape)){*name=draft;}ui.data_mut(|d|d.remove::<String>(id));}
    if !valid{response.on_hover_text("Expected a unique ASCII identifier");}
}

/// The host owns document sessions, close prompts and the docking tree.
/// Resolve the session after the tabs have processed activation.
pub fn host_mdi<H>(ui:&mut Ui,host:&mut H,height:f32,chrome:C,
    tabs:impl FnOnce(&mut H,&mut Ui),status:impl FnOnce(&mut H,&mut Ui),body:impl FnOnce(&mut H,&mut Ui)){
    egui::Panel::top("document_tabs").exact_size(height).frame(egui::Frame::NONE.fill(chrome))
        .show(ui,|ui|tabs(host,ui));
    egui::Panel::bottom("status_bar").exact_size(28.).frame(egui::Frame::NONE.fill(chrome)
        .inner_margin(egui::Margin::symmetric(8,2))).show(ui,|ui|status(host,ui));
    body(host,ui);
}

#[derive(Clone,Copy)]
pub enum SpanKind { Exposure, Classic, Motion }
/// One-based start and exclusive end. Property keys are distinct from
/// structural keys (MotionTracks::times), which alone support span retiming.
pub struct Exposure {
    pub start:u32, pub end:u32, pub kind:SpanKind, pub properties:Vec<u32>,
}
#[derive(Default)]
pub struct MixedTimeline {
    pub spans:Vec<Vec<Exposure>>,
    pub rows:Vec<(usize,Rect)>,
    pub split:f32, pub origin:f32,
    pub cell:Option<(usize,u32)>, pub double_click:bool,
    pub selection:Option<(usize,usize,u32,u32)>,
}
pub fn mixed_timeline<D>(ui:&mut Ui,s:&mut Scene<D>,active:&mut usize,frame:&mut u32,
    cell:&mut f32,tracks:&mut MotionTracks,grid:&mut MixedTimeline){
    grid.rows.clear();
    grid.cell=None;
    grid.double_click=false;
    timeline_impl(ui,s,active,frame,cell,true,true,Some(tracks),Some(grid));
}

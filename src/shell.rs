use super::*;
use std::time::{Instant,Duration};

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
pub struct Workspace<D>{
    mode:Mode,tabs:Vec<Tab<D>>,active:usize,next:u64,
    pub tools:Vec<Tool>,pub motion_editor:bool,
}
impl<D> Workspace<D>{
    pub fn new(mode:Mode)->Self{
        Self{mode,tabs:vec![],active:0,next:0,tools:vec![],motion_editor:false}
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
        egui::Panel::top("scenic.documents").show(ui,|ui|{
            ui.horizontal_wrapped(|ui|{
                host.menu(ui,self);
                for (i,t) in self.tabs.iter().enumerate(){
                    if ui.selectable_label(self.active==i,&t.document.title).clicked(){self.active=i;}
                }
                if let Some(t)=self.tabs.get(self.active) && ui.button("×").on_hover_text("Close document").clicked() && host.close(&t.document){
                    self.close_active();
                }
            });
        });
        let Some(t)=self.tabs.get_mut(self.active) else{return};
        let doc=&mut t.document;
        if doc.scenes.is_empty(){doc.scenes.push(Scene::new("Scene 1",host.new_layer()));}
        t.scene=t.scene.min(doc.scenes.len()-1);
        let old=t.scene;
        egui::Panel::top("scenic.scenes").show(ui,|ui|{
            ui.horizontal(|ui|{
                egui::ComboBox::from_id_salt("scene").selected_text(&doc.scenes[t.scene].name).show_ui(ui,|ui|{
                    for (i,s) in doc.scenes.iter().enumerate(){ui.selectable_value(&mut t.scene,i,&s.name);}
                });
                if ui.button("+ Scene").clicked(){
                    t.scene=doc.scenes.len();
                    doc.scenes.push(Scene::new(format!("Scene {}",t.scene+1),host.new_layer()));
                }
                if ui.add_enabled(doc.scenes.len()>1,egui::Button::new("− Scene")).clicked(){
                    doc.scenes.remove(t.scene);t.scene=t.scene.saturating_sub(1);t.layer=0;t.frame=1;t.clock=None;
                }
                if ui.button("Fit").clicked(){t.zoom=1.;t.pan=egui::Vec2::ZERO;}
            });
        });
        if old!=t.scene{t.layer=0;t.frame=1;t.clock=None;}
        let scene=&mut doc.scenes[t.scene];
        if scene.layers.is_empty(){scene.layers.push(Layer::new("Layer 1",host.new_layer()));}
        t.layer=t.layer.min(scene.layers.len()-1);
        scene.frames=scene.frames.max(1);
        let fps=doc.fps.map(|v|v.max(1));
        t.frame=t.frame.clamp(1,if fps.is_some(){scene.frames}else{1});
        if fps.is_none(){t.clock=None;}
        if let (Some(rate),Some((start,first)))=(fps,t.clock){
            let f=u64::from(first.saturating_sub(1))+(start.elapsed().as_secs_f64()*f64::from(rate)) as u64;
            if !t.looping && f>=u64::from(scene.frames){t.frame=scene.frames;t.clock=None;}
            else {t.frame=(f%u64::from(scene.frames)) as u32+1;ui.ctx().request_repaint_after(Duration::from_secs_f64(1./f64::from(rate)));}
        }
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i|!i.modifiers.command && i.key_pressed(egui::Key::V)){t.tool="select".into();}
        egui::Panel::left("scenic.tools").exact_size(46.).show(ui,|ui|{
            if icons::button(ui,"mouse-pointer-2","Select (V)",t.tool=="select"){t.tool="select".into();}
            for tool in &self.tools {if icons::button(ui,&tool.icon,&tool.label,t.tool==tool.id){t.tool.clone_from(&tool.id);}}
        });
        egui::Panel::right("scenic.properties").default_size(310.).show(ui,|ui|{
            egui::ScrollArea::vertical().show(ui,|ui|{
                ui.push_id((t.id,t.scene,t.layer),|ui|{
                    theme::section(ui,"document",theme::Section::Band,"Document",None,|ui|{
                        theme::row(ui,"Scene",|ui|{ui.text_edit_singleline(&mut scene.name);});
                        theme::row(ui,"Stage",|ui|{for v in &mut doc.size{ui.add(egui::DragValue::new(v).range(1..=100000));}});
                        if let Some(rate)=&mut doc.fps{
                            theme::row(ui,"FPS",|ui|{if ui.add(egui::DragValue::new(rate).range(1..=240)).changed(){t.clock=None;}});
                            let last=scene.layers.iter().flat_map(|l|l.keys.keys().chain(l.animation.scalar_channels.values().flat_map(|c|c.keys.keys()))).copied().max().unwrap_or(1).max(1);
                            theme::row(ui,"Frames",|ui|{ui.add(egui::DragValue::new(&mut scene.frames).range(last..=last.max(100000)));});
                            t.frame=t.frame.min(scene.frames);
                        }
                    });
                    let layer=&mut scene.layers[t.layer];
                    theme::row(ui,"Layer",|ui|{ui.text_edit_singleline(&mut layer.name);});
                    ui.add_enabled_ui(!layer.locked,|ui|host.properties(&mut PropertyPane{ui},layer,t.frame));
                });
            });
        });
        let timed=fps.is_some();
        if !timed || !self.motion_editor {t.motion=false;}
        egui::Panel::bottom("scenic.timeline").default_size(235.).resizable(true).show(ui,|ui|{
            ui.horizontal_wrapped(|ui|{
                if timed {
                    ui.selectable_value(&mut t.motion,false,"Timeline");
                    if self.motion_editor{ui.selectable_value(&mut t.motion,true,"Motion Editor");}
                    if icons::button(ui,if t.clock.is_some(){"pause"}else{"play"},"Play / Pause",false){
                        if t.clock.is_some(){t.clock=None;}else{if t.frame==scene.frames{t.frame=1;}t.clock=Some((Instant::now(),t.frame));ui.ctx().request_repaint();}
                    }
                    ui.checkbox(&mut t.looping,"Loop");
                    if ui.add(egui::DragValue::new(&mut t.frame).range(1..=scene.frames)).changed(){t.clock=None;}
                }else{ui.strong("Layers");}
                if !t.motion{
                    if icons::button(ui,"plus","New layer",false){
                        t.layer=scene.layers.len();scene.layers.push(Layer::new(format!("Layer {}",t.layer+1),host.new_layer()));
                    }
                    if icons::button(ui,"trash","Delete layer",false)&&scene.layers.len()>1&&!scene.layers[t.layer].locked{
                        scene.layers.remove(t.layer);t.layer=t.layer.min(scene.layers.len()-1);
                    }
                    if ui.button("↑").clicked()&&t.layer>0{scene.layers.swap(t.layer,t.layer-1);t.layer-=1;}
                    if ui.button("↓").clicked()&&t.layer+1<scene.layers.len(){scene.layers.swap(t.layer,t.layer+1);t.layer+=1;}
                    if timed{
                        let l=&mut scene.layers[t.layer];
                        if !l.locked && (ui.button("+ Key").clicked()||(!ui.ctx().egui_wants_keyboard_input()&&ui.input(|i|i.key_pressed(egui::Key::F6)))) && let Some(k)=l.held(t.frame).cloned(){l.keys.entry(t.frame).or_insert(k);}
                        if ui.add_enabled(!l.locked&&t.frame>1,egui::Button::new("− Key")).clicked(){l.keys.remove(&t.frame);}
                        ui.add(egui::Slider::new(&mut t.cell,4.0..=48.).show_value(false));
                    }
                }
            });
            ui.push_id((t.id,t.scene),|ui|{
                let prev=t.frame;
                if t.motion{
                    ui.push_id(t.layer,|ui|motion_editor::show(ui,&mut scene.layers[t.layer],&mut t.frame,scene.frames));
                }else{timeline(ui,scene,&mut t.layer,&mut t.frame,t.cell,timed);}
                if t.frame!=prev{t.clock=None;}
            });
        });
        egui::CentralPanel::default().show(ui,|ui|{
            if let Some(stage)=stage(ui,doc.size,&mut t.pan,&mut t.zoom){host.stage(&stage,scene,&mut t.layer,t.frame,&t.tool);}
        });
    }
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
    let count=s.frames.max(1);
    let cell=cell.clamp(4.,48.);
    egui::ScrollArea::both().show(ui,|ui|{
        let left=210.;
        let width=if timed{cell*count as f32}else{0.};
        let (rect,r)=ui.allocate_exact_size(vec2(left+width,(s.layers.len()+1) as f32*26.),Sense::click_and_drag());
        let x0=rect.left()+left;
        let x=|f:u32|x0+(f as f32-0.5)*cell;
        let at=|px:f32|(((px-x0)/cell).floor().max(0.) as u32).saturating_add(1).min(count);
        let p=ui.painter_at(rect);
        let clip=p.clip_rect();
        let lo=at(clip.left());let hi=at(clip.right());
        if timed{
            for f in lo..=hi{
                if f==1||f%5==0{
                    p.line_segment([pos2(x(f),rect.top()),pos2(x(f),rect.bottom())],Stroke::new(1.,T.separator));
                    p.text(pos2(x(f),rect.top()+12.),egui::Align2::CENTER_CENTER,f.to_string(),theme::font(theme::Type::Caption),T.text_dim);
                }
            }
        }
        if (r.clicked()||r.dragged()) && let Some(q)=r.interact_pointer_pos(){
            if timed && q.x>=x0{*frame=at(q.x);}
            let row=((q.y-rect.top())/26.) as usize;
            if row>0 && row<=s.layers.len(){
                *active=row-1;
                let layer=&mut s.layers[*active];
                if r.clicked() && q.x<rect.left()+24.{layer.visible=!layer.visible;}
                else if r.clicked() && q.x<rect.left()+48.{layer.locked=!layer.locked;}
            }
        }
        for (i,l) in s.layers.iter().enumerate(){
            let y=rect.top()+39.+i as f32*26.;
            if y<clip.top()-13.||y>clip.bottom()+13.{continue}
            if i==*active {p.rect_filled(Rect::from_center_size(pos2(rect.center().x,y),vec2(rect.width(),25.)),0.,T.accent_dim);}
            for (dx,name) in [(12.,if l.visible{"eye"}else{"eye-off"}),(36.,if l.locked{"lock"}else{"lock-open"})]{
                icons::draw(&p,Rect::from_center_size(pos2(rect.left()+dx,y),vec2(16.,16.)),name,T.text);
            }
            p.with_clip_rect(clip.intersect(Rect::from_min_max(rect.min,pos2(x0,rect.bottom())))).text(pos2(rect.left()+52.,y),egui::Align2::LEFT_CENTER,&l.name,egui::FontId::proportional(13.),T.text);
            if timed {
                for (&f,k) in l.keys.range(lo..=hi){
                    p.circle_filled(pos2(x(f),y),4.,if k.tween{ACCENT}else{T.text});
                }
            }
        }
        if timed{p.line_segment([pos2(x(*frame),rect.top()),pos2(x(*frame),rect.bottom())],Stroke::new(2.,ACCENT));}
    });
}

use ui_scenic::{egui,theme,Document,Extension,Layer,Mode,PropertyPane,Scene,Stage,Workspace};
use egui::{pos2,Color32};

struct Studio(Workspace<[f32;2]>);
struct Shapes;
impl Extension<[f32;2]> for Shapes {
    fn new_layer(&mut self)->[f32;2]{[200.,180.]}
    fn menu(&mut self,ui:&mut egui::Ui,w:&mut Workspace<[f32;2]>){
        if ui.button("New").clicked(){let _=w.open(Document::new("Untitled",[800,480],Some(24.0),self.new_layer()));}
    }
    fn properties(&mut self,p:&mut PropertyPane<'_>,l:&mut Layer<[f32;2]>,f:u32){
        p.section("point","Point",|ui|{
            if let Some((_,k))=l.keys.range_mut(..=f).next_back(){
                for (i,label) in ["X","Y"].iter().enumerate(){
                    theme::row(ui,label,|ui|{ui.add(egui::DragValue::new(&mut k.data[i]));});
                }
            }
            if ui.button("Enable radius channel").clicked(){l.animation.register("Radius",32.,false);}
        });
    }
    fn stage(&mut self,s:&Stage,scene:&mut Scene<[f32;2]>,active:&mut usize,f:u32,tool:&str){
        if tool=="place" && s.response.clicked() && let Some(p)=s.response.interact_pointer_pos().filter(|p|s.rect.contains(*p)){
            let l=&mut scene.layers[*active];
            if l.visible && !l.locked && let Some((_,k))=l.keys.range_mut(..=f).next_back(){
                let q=s.world(p);k.data=[q.x,q.y];
            }
        }
        for (i,l) in scene.layers.iter().enumerate().rev(){
            if !l.visible{continue}
            let Some(k)=l.held(f) else{continue};
            let mut at=pos2(k.data[0],k.data[1]);
            if let Some((a,b,t))=l.span(f,"Position"){at=pos2(a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t);}
            let r=l.animation.sample("Radius",f).unwrap_or(32.).max(1.);
            if tool=="select" && s.response.clicked() && !l.locked && s.response.interact_pointer_pos().is_some_and(|p|p.distance(s.screen(at))<=r*s.scale){
                *active=i;
                s.painter.ctx().request_repaint();
            }
            s.painter.circle_filled(s.screen(at),r*s.scale,if i==*active{Color32::LIGHT_BLUE}else{Color32::GRAY});
        }
    }
}
impl eframe::App for Studio {
    fn raw_input_hook(&mut self,ctx:&egui::Context,raw:&mut egui::RawInput){ui_scenic::numeric_drag::raw_input(ctx,raw);}
    fn ui(&mut self,ui:&mut egui::Ui,_:&mut eframe::Frame){self.0.show(ui,&mut Shapes);}
}
fn main()->eframe::Result<()>{
    eframe::run_native("UI Scenic",Default::default(),Box::new(|cc|{
        theme::restyle(&cc.egui_ctx,theme::T);
        let mut w=Workspace::new(Mode::Mdi);
        w.motion_editor=true;
        w.add_tool("place","Place point","plus");
        let mut d=Document::new("Animation",[800,480],Some(24.0),[200.,180.]);
        d.scenes[0].layers[0].animation.register("Radius",32.,false);
        let _=w.open(d);
        let _=w.open(Document::new("Still",[640,480],None,[320.,240.]));
        Ok(Box::new(Studio(w)))
    }))
}

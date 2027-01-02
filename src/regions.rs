//! Shared timing-region UI and presentation data.
use egui::{Ui,Rect,Color32 as C,Stroke,pos2,vec2};
use crate::theme::T;
#[derive(Clone,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct TimingRegion {pub name:String,pub color:[u8;3],pub start:Option<u32>,pub end:Option<u32>,pub locked:bool,#[serde(default)] pub hidden:bool}
impl TimingRegion {
    pub fn contains(&self,t:f32)->bool{self.start.is_none_or(|a|t>=a as f32)&&self.end.is_none_or(|b|t<=b as f32)}
    pub fn band(&self,last:u32)->crate::motion_editor::Band{crate::motion_editor::Band{start:self.start.unwrap_or(1) as f32,end:self.end.unwrap_or(last) as f32,hidden:self.hidden,open_start:self.start.is_none(),open_end:self.end.is_none(),name:self.name.clone(),color:self.color,locked:self.locked}}
}
pub fn bands(rows:&[TimingRegion],last:u32)->Vec<crate::motion_editor::Band>{rows.iter().map(|r|r.band(last)).collect()}
pub fn button(ui:&mut Ui,id:egui::Id){let open=opened(ui,id);if crate::icons::button(ui,"timeranges","Regions",open){ui.data_mut(|d|d.insert_temp(id,!open));}}
pub fn opened(ui:&Ui,id:egui::Id)->bool{ui.data(|d|d.get_temp::<bool>(id)).unwrap_or(false)}
pub fn split(ui:&mut Ui,id:egui::Id,body:Rect)->Option<(Ui,Ui)>{
    let side=242_f32.min(body.width()*0.46);
    if !opened(ui,id)||side<=18.||body.height()<=20.{return None;}
    ui.allocate_rect(body,egui::Sense::hover());
    let x=body.right()-side;let left=Rect::from_min_max(body.min,pos2(x,body.bottom()));let right=Rect::from_min_max(pos2(x,body.top()),body.max);
    let mut content=ui.new_child(egui::UiBuilder::new().id_salt("region_content").max_rect(left));content.set_clip_rect(left.intersect(ui.clip_rect()));
    ui.painter().vline(x,right.y_range(),Stroke::new(1.,T.separator));
    let mut panel=ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(right.shrink2(vec2(2.,2.))));panel.set_clip_rect(right.intersect(ui.clip_rect()));Some((content,panel))
}
pub fn edit(ui:&mut Ui,regions:&mut Vec<TimingRegion>,now:u32,last:u32)->bool{
    let before=regions.clone();let last=last.max(1);let now=now.max(1);
        let colors=[[83,186,240],[251,166,86],[77,205,149],[210,125,238],[240,98,123]];
        ui.spacing_mut().item_spacing.x=3.;
        let width=ui.available_width();
        egui::ScrollArea::vertical().id_salt("region_rows").auto_shrink([false,false]).show(ui,|ui|{
            ui.horizontal(|ui|{
                for (label,start,end) in [("+ Range",Some(now),Some(now)),("+ From",Some(now),None),("+ Until",None,Some(now))]{
                    if ui.button(label).clicked(){
                        let i=regions.len();
                        let mut n=1; while regions.iter().any(|r|r.name==format!("Region_{n}")){n+=1;}
                        regions.push(TimingRegion{hidden:false,name:format!("Region_{n}"),color:colors[i%colors.len()],start,end,locked:false});
                    }
                }
            });
            let mut remove=None;
            for (i,b) in regions.iter_mut().enumerate(){
                ui.push_id(i,|ui|{
                    let [r,g,blue]=b.color;
                    let active=b.contains(now as f32);
                    let fill=if active{C::from_rgba_unmultiplied(r,g,blue,58)}else{T.panel_alt};
                    let row=egui::Frame::NONE.fill(fill).inner_margin(2).show(ui,|ui|{
                        ui.set_width((width.min(ui.available_width()+4.)-4.).max(120.));
                        ui.horizontal(|ui|{
                            ui.add_space(3.);
                            if crate::icons::button(ui,if b.hidden{"eye-off"}else{"eye"},"Show on Timeline and Motion Editor",!b.hidden){b.hidden=!b.hidden;}
                            ui.color_edit_button_srgb(&mut b.color);
                            ui.add(egui::TextEdit::singleline(&mut b.name).desired_width((ui.available_width()-74.).max(28.)));
                            if crate::icons::button(ui,if b.locked{"lock"}else{"lock-open"},"Protect frames and keys",b.locked){b.locked=!b.locked;}
                            if crate::icons::button(ui,"trash","Delete region",false){remove=Some(i);}
                        });
                        ui.horizontal(|ui|{
                            ui.add_space(3.);
                            let mut start=b.start.is_some();
                            if ui.add_enabled(b.end.is_some(),egui::Checkbox::new(&mut start,"Start")).changed(){
                                b.start=start.then_some(now.min(b.end.unwrap_or(last)));
                            }
                            if let Some(t)=&mut b.start{
                                let max=b.end.unwrap_or(last.max(*t)).max(1);
                                ui.add(crate::numeric_drag::DragValue::new(t).range(1..=max));
                            }
                            let mut end=b.end.is_some();
                            if ui.add_enabled(b.start.is_some(),egui::Checkbox::new(&mut end,"End")).changed(){
                                b.end=end.then_some(now.max(b.start.unwrap_or(1)));
                            }
                            if let Some(t)=&mut b.end{
                                let min=b.start.unwrap_or(1);
                                let max=last.max(min).max(*t);
                                ui.add(crate::numeric_drag::DragValue::new(t).range(min..=max));
                            }
                        });
                    }).response.rect;
                    if active{ui.painter().vline(row.left()+1.,row.y_range(),Stroke::new(3.,C::from_rgb(r,g,blue)));}
                });
            }
            if let Some(i)=remove{regions.remove(i);}
        });
    *regions!=before
}
pub fn stage_marks(p:&egui::Painter,stage:Rect,regions:&[TimingRegion],frame:u32){
    let clip=p.clip_rect();
    let mut label_x=stage.right().min(clip.right()-42.)-5.;
    let mut right_y=stage.bottom().min(clip.bottom()-8.);
    for (i,b) in regions.iter().filter(|b|!b.hidden && b.contains(frame as f32)).enumerate(){
        let [r,g,blue]=b.color;
        let color=C::from_rgb(r,g,blue);
        let stroke=Stroke::new(if b.locked{1.5}else{3.5},color);
        let outer=stage.expand(5.+i as f32*5.);
        let len=20_f32.min(outer.width()*0.3).min(outer.height()*0.3);
        for (q,dx,dy) in [(outer.left_top(),len,len),(outer.right_top(),-len,len),(outer.left_bottom(),len,-len),(outer.right_bottom(),-len,-len)]{
            p.line_segment([q,q+vec2(dx,0.)],stroke);
            p.line_segment([q,q+vec2(0.,dy)],stroke);
        }
        let bottom=stage.bottom()+13.;
        let y=if bottom+8.<=clip.bottom(){bottom}else{stage.top()-13.};
        let name=p.layout_no_wrap(b.name.clone(),egui::FontId::proportional(12.),color);
        let width=name.size().x;
        let right=stage.right()+12.;
        if right>=clip.left() && right+width+20.<=clip.right() && right_y>=clip.top()+7.{
            p.galley(pos2(right,right_y-name.size().y*0.5),name,color);
            if b.locked{crate::icons::draw(p,Rect::from_center_size(pos2(right+width+10.,right_y),vec2(14.,14.)),"lock",color);}
            right_y-=16.;
        }else if y>=clip.top()+7. && y<=clip.bottom()-7.{
            label_x-=width+if b.locked{18.}else{0.};
            p.galley(pos2(label_x,y-name.size().y*0.5),name,color);
            if b.locked{crate::icons::draw(p,Rect::from_center_size(pos2(label_x+width+10.,y),vec2(14.,14.)),"lock",color);}
            label_x-=12.;
        }else if clip.right()-stage.right()>22.{
            let at=pos2(stage.right()+7.+i as f32*16.,stage.bottom().min(clip.bottom())-10.);
            p.add(egui::epaint::TextShape::new(at,name,color).with_angle(-std::f32::consts::FRAC_PI_2));
            if b.locked{crate::icons::draw(p,Rect::from_center_size(at-vec2(0.,width+10.),vec2(13.,13.)),"lock",color);}
        }
    }
}

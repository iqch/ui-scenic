//! SVG registry per egui context. The application can override embedded assets.
use super::*;
pub enum Icon {ChevronDown,ChevronRight}
pub fn paint(p:&egui::Painter,rect:Rect,icon:Icon,color:C){
    draw(p,rect,match icon {Icon::ChevronDown=>"chevron-down",Icon::ChevronRight=>"chevron-right"},color);
}
type IconCache = std::collections::HashMap<String, egui::TextureHandle>;
fn cache_id()->egui::Id{
    static ID: std::sync::OnceLock<egui::Id> = std::sync::OnceLock::new();
    *ID.get_or_init(|| egui::Id::unique("ui-scenic.svg-cache"))
}
pub fn register(ctx:&egui::Context,name:&str,bytes:&[u8])->Result<(),String>{
    let mut image=egui_extras::image::load_svg_bytes(bytes,&Default::default()).map_err(|e|format!("{e:?}"))?;
    for pixel in &mut image.pixels {*pixel=C::from_white_alpha(pixel.a());}
    let handle=ctx.load_texture(name.to_owned(),image,egui::TextureOptions::LINEAR);
    ctx.data_mut(|d|{
        d.get_temp_mut_or_default::<IconCache>(cache_id()).insert(name.to_owned(),handle);
    });
    Ok(())
}
pub fn load(ctx:&egui::Context,name:&str,path:impl AsRef<std::path::Path>)->Result<(),String>{
    register(ctx,name,&std::fs::read(path).map_err(|e|e.to_string())?)
}
fn builtin(name:&str)->Option<&'static [u8]>{
    match name {
        "auto-key"=>Some(include_bytes!("../assets/icons/auto-key.svg")),
        "timeranges"=>Some(include_bytes!("../assets/icons/timeranges.svg")),
        "channel-key-on"=>Some(include_bytes!("../assets/icons/channel-key-on.svg")),
        "channel-key-off"=>Some(include_bytes!("../assets/icons/channel-key-off.svg")),
        "chevron-left"=>Some(include_bytes!("../assets/icons/chevron-left.svg")),
        "up"=>Some(include_bytes!("../assets/icons/up.svg")),
        "chevrons-left"=>Some(include_bytes!("../assets/icons/chevrons-left.svg")),
        "chevrons-right"=>Some(include_bytes!("../assets/icons/chevrons-right.svg")),
        "rotate-cw"=>Some(include_bytes!("../assets/icons/rotate-cw.svg")),
        "anicraft-insert-keyframe"=>Some(include_bytes!("../assets/icons/anicraft-insert-keyframe.svg")),
        "anicraft-layer"=>Some(include_bytes!("../assets/icons/anicraft-layer.svg")),

        "chevron-down"=>Some(include_bytes!("../assets/icons/chevron-down.svg")),
        "chevron-right"=>Some(include_bytes!("../assets/icons/chevron-right.svg")),
        "eye-off"=>Some(include_bytes!("../assets/icons/eye-off.svg")),
        "eye"=>Some(include_bytes!("../assets/icons/eye.svg")),
        "lock-open"=>Some(include_bytes!("../assets/icons/lock-open.svg")),
        "lock"=>Some(include_bytes!("../assets/icons/lock.svg")),
        "mouse-pointer-2"=>Some(include_bytes!("../assets/icons/mouse-pointer-2.svg")),
        "pause"=>Some(include_bytes!("../assets/icons/pause.svg")),
        "play"=>Some(include_bytes!("../assets/icons/play.svg")),
        "plus"=>Some(include_bytes!("../assets/icons/plus.svg")),
        "trash"=>Some(include_bytes!("../assets/icons/trash.svg")),
        "zoom-in"=>Some(include_bytes!("../assets/icons/zoom-in.svg")),
        _=>None,
    }
}
pub fn draw(p:&egui::Painter,rect:Rect,name:&str,color:C){
    let fetch=||p.ctx().data_mut(|d|d.get_temp_mut_or_default::<IconCache>(cache_id()).get(name).cloned());
    let image=fetch().or_else(||{register(p.ctx(),name,builtin(name)?).ok()?;fetch()});
    if let Some(t)=image {p.image(t.id(),rect,Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),color);}
    else {p.text(rect.center(),egui::Align2::CENTER_CENTER,"?",egui::FontId::proportional(14.),color);}
}
pub fn button(ui:&mut Ui,name:&str,label:&str,active:bool)->bool{
    let (rect,r)=ui.allocate_exact_size(vec2(28.,28.),Sense::click());
    if active||r.hovered(){ui.painter().rect_filled(rect,3.,if active{T.active}else{T.hover});}
    draw(ui.painter(),rect.shrink(5.),name,if active{T.accent_text}else{T.text});
    r.on_hover_text(label).clicked()
}

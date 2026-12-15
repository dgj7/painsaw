use crate::support::color::Color;
use crate::support::texture::Texture;

///
/// storage for a material: description of what a mesh surface looks like when rendered.
///
/// # fields
/// - **name**: _the name of the material_
///   - _brick_
///   - _glass_
///   - _rubber_
/// - **diffuse_texture**: _main regular image for the material_
/// - **diffuse_color**: _main regular color for the material_
///
/// # future fields
/// - **normal_texture**: _for faking small surface details_
///   - _bumps_
///   - _dents_
///   - _grooves_
///   - _fabric_
///   - _brick roughness_
/// - **specular_texture**: _shininess or reflectivity_
/// - **specular_color**: _color of the shiny spot caused by reflected light_
/// - **shininess**: _how sharp/broad the shiny highlight is_
///   - **low**: _wide, soft light; more matte or rough_
///   - **high**: _small, tight, sharp highlight; more glossy, polished, mirror-like_
///
pub struct Material {
    pub name: Option<String>,
    pub diffuse_texture: Option<Texture>,
    pub diffuse_color: Color,

    // todo: for later
    pub normal_texture: Option<Texture>,
    pub specular_texture: Option<Texture>,
    pub specular_color: Color,
    pub shininess: f32,
}

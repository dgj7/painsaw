//!
//! parser for wavefront obj files.
//!
//! the expected format is https://en.wikipedia.org/wiki/Wavefront_.obj_file
//!
//! the typical file extension is .obj
//!

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Error, ErrorKind, Seek};
use std::path::Path;
use crate::geometry::primitive::v2d::Vertex2D;
use crate::geometry::primitive::v3d::Vertex3D;
use crate::support::asset::{
    Asset3D,
    Asset3DLoadContext,
    Asset3DLoader,
    Material,
    Mesh3D,
};
use crate::support::asset::mesh::MeshVertex3D;
use crate::support::color::Color;
use crate::support::texture::TextureUsage;

///
/// dummy struct for wavefront obj file parser.
///
pub struct WObj {}

struct MeshBuilder {
    vertices: Vec<MeshVertex3D>,
    indices: Vec<u32>,
    vertex_to_index: HashMap<(usize, Option<usize>, Option<usize>), u32>,
    material_index: Option<usize>,
}

impl MeshBuilder {
    fn new(material_index: Option<usize>) -> MeshBuilder {
        MeshBuilder {
            vertices: Vec::new(),
            indices: Vec::new(),
            vertex_to_index: HashMap::new(),
            material_index,
        }
    }

    fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    fn build(self) -> Mesh3D {
        Mesh3D {
            vertices: self.vertices,
            indices: self.indices,
            material_index: self.material_index,
        }
    }
}

///
/// implement the parser.
///
impl Asset3DLoader for WObj {
    fn load_from_buf_read_with_context<R: BufRead + Seek>(
        reader: R,
        context: &Asset3DLoadContext,
    ) -> std::io::Result<Asset3D> {
        let mut name = String::new();

        let mut temp_positions: Vec<[f32; 3]> = Vec::new();
        let mut temp_tex_coords: Vec<[f32; 2]> = Vec::new();
        let mut temp_normals: Vec<[f32; 3]> = Vec::new();

        let mut meshes: Vec<Mesh3D> = Vec::new();
        let mut materials: Vec<Material> = Vec::new();
        let mut material_name_to_index: HashMap<String, usize> = HashMap::new();
        let mut current_mesh = MeshBuilder::new(None);

        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            let mut parts = trimmed.split_whitespace();
            let header = match parts.next() {
                Some(h) => h,
                None => continue,
            };

            match header {
                /* material library */
                "mtllib" => {
                    let material_path = parts.collect::<Vec<&str>>().join(" ");
                    if !material_path.is_empty() {
                        load_mtl(
                            context,
                            &material_path,
                            &mut materials,
                            &mut material_name_to_index,
                        )?;
                    }
                }
                /* material usage */
                "usemtl" => {
                    let material_name = parts.collect::<Vec<&str>>().join(" ");
                    let material_index = material_name_to_index.get(&material_name).copied();

                    if !current_mesh.is_empty() {
                        meshes.push(current_mesh.build());
                    }

                    current_mesh = MeshBuilder::new(material_index);
                }
                /* object name */
                "o" => {
                    name = parts.collect::<Vec<&str>>().join(" ");
                }
                /* positions */
                "v" => {
                    let x = parse_next_f32(&mut parts, "OBJ: missing vertex x coordinate")?;
                    let y = parse_next_f32(&mut parts, "OBJ: missing vertex y coordinate")?;
                    let z = parse_next_f32(&mut parts, "OBJ: missing vertex z coordinate")?;
                    temp_positions.push([x, y, z]);
                }
                /* tex coords */
                "vt" => {
                    let u = parse_next_f32(&mut parts, "OBJ: missing texture u coordinate")?;
                    let v = parse_next_f32(&mut parts, "OBJ: missing texture v coordinate")?;
                    temp_tex_coords.push([u, v]);
                }
                /* normals */
                "vn" => {
                    let x = parse_next_f32(&mut parts, "OBJ: missing normal x coordinate")?;
                    let y = parse_next_f32(&mut parts, "OBJ: missing normal y coordinate")?;
                    let z = parse_next_f32(&mut parts, "OBJ: missing normal z coordinate")?;
                    temp_normals.push([x, y, z]);
                }
                /* faces */
                "f" => {
                    let mut face_indices: Vec<u32> = Vec::new();

                    for vertex_str in parts {
                        let key = parse_obj_face_vertex(
                            vertex_str,
                            temp_positions.len(),
                            temp_tex_coords.len(),
                            temp_normals.len(),
                        )?;

                        let vertex_index = match current_mesh.vertex_to_index.get(&key) {
                            Some(&existing_index) => existing_index,
                            None => {
                                let position = temp_positions.get(key.0).ok_or_else(|| {
                                    Error::new(
                                        ErrorKind::InvalidData,
                                        format!("OBJ: position index out of range: {}", key.0 + 1),
                                    )
                                })?;

                                let tex_coord = match key.1 {
                                    Some(tex_idx) => {
                                        let tex_coord = temp_tex_coords.get(tex_idx).ok_or_else(|| {
                                            Error::new(
                                                ErrorKind::InvalidData,
                                                format!(
                                                    "OBJ: texture coordinate index out of range: {}",
                                                    tex_idx + 1
                                                ),
                                            )
                                        })?;

                                        Some(Vertex2D::new(tex_coord[0], tex_coord[1]))
                                    }
                                    None => None,
                                };

                                let normal = match key.2 {
                                    Some(norm_idx) => {
                                        let normal = temp_normals.get(norm_idx).ok_or_else(|| {
                                            Error::new(
                                                ErrorKind::InvalidData,
                                                format!(
                                                    "OBJ: normal index out of range: {}",
                                                    norm_idx + 1
                                                ),
                                            )
                                        })?;

                                        Some(Vertex3D::new(normal[0], normal[1], normal[2]))
                                    }
                                    None => None,
                                };

                                let new_index = current_mesh.vertices.len() as u32;

                                current_mesh.vertices.push(MeshVertex3D {
                                    position: Vertex3D::new(position[0], position[1], position[2]),
                                    tex_coord,
                                    normal,
                                    tangent: None,
                                    bitangent: None,
                                });

                                current_mesh.vertex_to_index.insert(key, new_index);

                                new_index
                            }
                        };

                        face_indices.push(vertex_index);
                    }

                    if face_indices.len() < 3 {
                        return Err(Error::new(
                            ErrorKind::InvalidData,
                            "OBJ: face must contain at least 3 vertices",
                        ));
                    }

                    // Triangulate as a fan:
                    // quad 0,1,2,3 becomes 0,1,2 and 0,2,3.
                    for i in 1..face_indices.len() - 1 {
                        current_mesh.indices.push(face_indices[0]);
                        current_mesh.indices.push(face_indices[i]);
                        current_mesh.indices.push(face_indices[i + 1]);
                    }
                }
                _ => {
                    // s, g, l, p
                }
            }
        }

        if !current_mesh.is_empty() {
            meshes.push(current_mesh.build());
        }

        if meshes.is_empty() {
            meshes.push(Mesh3D {
                vertices: Vec::new(),
                indices: Vec::new(),
                material_index: None,
            });
        }

        Ok(Asset3D {
            id: 0,
            name,
            meshes,
            materials,
        })
    }
}

fn load_mtl(
    context: &Asset3DLoadContext,
    material_path: &str,
    materials: &mut Vec<Material>,
    material_name_to_index: &mut HashMap<String, usize>,
) -> std::io::Result<()> {
    let path = context.resolve_path(material_path);
    let file = File::open(&path)?;
    let reader = BufReader::new(file);

    let mtl_base_dir = path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();

    let texture_context = Asset3DLoadContext::new(mtl_base_dir);

    let mut current_material: Option<Material> = None;

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();

        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let mut parts = trimmed.split_whitespace();
        let header = match parts.next() {
            Some(header) => header,
            None => continue,
        };

        match header {
            "newmtl" => {
                push_material(materials, material_name_to_index, current_material.take());

                let name = parts.collect::<Vec<&str>>().join(" ");
                current_material = Some(default_material(Some(name)));
            }
            "Kd" => {
                if let Some(material) = current_material.as_mut() {
                    let red = parse_next_f32(&mut parts, "MTL: missing diffuse red value")?;
                    let green = parse_next_f32(&mut parts, "MTL: missing diffuse green value")?;
                    let blue = parse_next_f32(&mut parts, "MTL: missing diffuse blue value")?;

                    material.diffuse_color = Color::from_rgba(red, green, blue, 1.0);
                }
            }
            "Ns" => {
                if let Some(material) = current_material.as_mut() {
                    material.shininess = parse_next_f32(&mut parts, "MTL: missing shininess value")?;
                }
            }
            "map_Kd" => {
                if let Some(material) = current_material.as_mut() {
                    let texture_path = parts.collect::<Vec<&str>>().join(" ");
                    if !texture_path.is_empty() {
                        material.diffuse_texture = Some(
                            texture_context.load_texture(texture_path, TextureUsage::Diffuse)?,
                        );
                    }
                }
            }
            "map_Bump" | "bump" | "norm" => {
                if let Some(material) = current_material.as_mut() {
                    let texture_path = parts.collect::<Vec<&str>>().join(" ");
                    if !texture_path.is_empty() {
                        material.normal_texture = Some(
                            texture_context.load_texture(texture_path, TextureUsage::Normal)?,
                        );
                    }
                }
            }
            _ => {
                // Ka, Ks, d, Tr, illum, map_Bump, map_Ks, etc. can be added here later.
            }
        }
    }

    push_material(materials, material_name_to_index, current_material.take());

    Ok(())
}

fn default_material(name: Option<String>) -> Material {
    Material {
        name,
        diffuse_texture: None,
        diffuse_color: Color::from_rgba(1.0, 1.0, 1.0, 1.0),
        normal_texture: None,
        specular_texture: None,
        specular_color: Color::from_rgba(1.0, 1.0, 1.0, 1.0),
        shininess: 0.0,
    }
}

fn push_material(
    materials: &mut Vec<Material>,
    material_name_to_index: &mut HashMap<String, usize>,
    material: Option<Material>,
) {
    let Some(material) = material else {
        return;
    };

    let index = materials.len();

    if let Some(name) = material.name.clone() {
        material_name_to_index.insert(name, index);
    }

    materials.push(material);
}

fn parse_next_f32<'a, I>(parts: &mut I, error: &'static str) -> std::io::Result<f32>
where
    I: Iterator<Item = &'a str>,
{
    let value = parts
        .next()
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, error))?;

    value
        .parse::<f32>()
        .map_err(|_| Error::new(ErrorKind::InvalidData, format!("invalid float: [{}]", value)))
}

fn parse_obj_face_vertex(
    vertex_str: &str,
    position_count: usize,
    tex_coord_count: usize,
    normal_count: usize,
) -> std::io::Result<(usize, Option<usize>, Option<usize>)> {
    let mut indices = vertex_str.split('/');

    let pos_idx = parse_obj_index(
        indices.next(),
        position_count,
        "OBJ: missing face position index",
        "OBJ: invalid face position index",
    )?;

    let tex_idx = match indices.next() {
        Some("") | None => None,
        Some(value) => Some(parse_obj_index(
            Some(value),
            tex_coord_count,
            "OBJ: missing face texture coordinate index",
            "OBJ: invalid face texture coordinate index",
        )?),
    };

    let norm_idx = match indices.next() {
        Some("") | None => None,
        Some(value) => Some(parse_obj_index(
            Some(value),
            normal_count,
            "OBJ: missing face normal index",
            "OBJ: invalid face normal index",
        )?),
    };

    if indices.next().is_some() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("OBJ: invalid face vertex: {}", vertex_str),
        ));
    }

    Ok((pos_idx, tex_idx, norm_idx))
}

fn parse_obj_index(
    value: Option<&str>,
    item_count: usize,
    missing_error: &'static str,
    invalid_error: &'static str,
) -> std::io::Result<usize> {
    let value = value.ok_or_else(|| Error::new(ErrorKind::InvalidData, missing_error))?;

    let index = value
        .parse::<isize>()
        .map_err(|_| Error::new(ErrorKind::InvalidData, format!("{}: {}", invalid_error, value)))?;

    if index == 0 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "OBJ: indices must not be 0",
        ));
    }

    let resolved = if index > 0 {
        index - 1
    } else {
        item_count as isize + index
    };

    if resolved < 0 || resolved >= item_count as isize {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("OBJ: index out of range: {}", value),
        ));
    }

    Ok(resolved as usize)
}

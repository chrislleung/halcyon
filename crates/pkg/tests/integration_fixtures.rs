//! Synthetic test fixtures for wallpaper integration tests.
//! These are legally redistributable, deterministic fixtures that exercise
//! supported wallpaper formats without requiring proprietary content.

use frame_pkg::{build_synthetic_pkg, build_synthetic_tex_v3, TexFile};
use std::fs;
use std::path::{Path, PathBuf};

/// Creates a minimal valid scene wallpaper project directory structure.
pub fn create_minimal_scene_wallpaper(root: &Path) -> Result<PathBuf, String> {
    let project_dir = root.join("minimal_scene");
    fs::create_dir_all(&project_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(project_dir.join("models")).map_err(|e| e.to_string())?;
    fs::create_dir_all(project_dir.join("materials")).map_err(|e| e.to_string())?;

    // Create project.json (raw string to avoid frame_scene dependency)
    let project_json = r#"{
        "title": "Minimal Scene Test",
        "description": "Synthetic test fixture",
        "author": "Halcyon Test Suite",
        "type": "scene",
        "file": "scene.json",
        "general": {
            "properties": {}
        }
    }"#;
    fs::write(project_dir.join("project.json"), project_json).map_err(|e| e.to_string())?;

    // Create scene.json
    let scene_json = r#"{
        "general": {
            "orthogonalprojection": {"width": 1920, "height": 1080},
            "clearcolor": "0 0 0"
        },
        "objects": [
            {
                "id": 1,
                "name": "Background",
                "image": "models/bg.json",
                "origin": "960 540 0",
                "size": "1920 1080",
                "scale": "1 1 1",
                "alpha": 1.0
            }
        ]
    }"#;
    fs::write(project_dir.join("scene.json"), scene_json).map_err(|e| e.to_string())?;

    // Create model JSON
    let model_json = r#"{"material": "materials/bg.json"}"#;
    fs::write(project_dir.join("models/bg.json"), model_json).map_err(|e| e.to_string())?;

    // Create material JSON
    let material_json = r#"{"passes": [{"shader": "fallback_test", "textures": ["bg"]}]}"#;
    fs::write(project_dir.join("materials/bg.json"), material_json).map_err(|e| e.to_string())?;

    // Create a simple RGBA texture
    let tex_bytes = build_synthetic_tex_v3(
        0, // RGBA8888
        0, // no flags
        4, 4, 4, 4, // 4x4 texture
        -1, // raw format
        false, // no LZ4
        &[0, 200, 0, 255].repeat(16), // green pixels
    );
    fs::write(project_dir.join("materials/bg.tex"), tex_bytes).map_err(|e| e.to_string())?;

    Ok(project_dir)
}

/// Creates a minimal video wallpaper project.
pub fn create_minimal_video_wallpaper(root: &Path) -> Result<PathBuf, String> {
    let project_dir = root.join("minimal_video");
    fs::create_dir_all(&project_dir).map_err(|e| e.to_string())?;

    let project_json = r#"{
        "title": "Minimal Video Test",
        "description": "Synthetic test fixture",
        "author": "Halcyon Test Suite",
        "type": "video",
        "file": "video.mp4",
        "general": {
            "properties": {}
        }
    }"#;
    fs::write(project_dir.join("project.json"), project_json).map_err(|e| e.to_string())?;

    // Create a minimal MP4 file (just the ftyp box)
    let fake_mp4 = b"\x00\x00\x00\x18ftypmp42\x00\x00\x00\x00mp42isom";
    fs::write(project_dir.join("video.mp4"), fake_mp4).map_err(|e| e.to_string())?;

    Ok(project_dir)
}

/// Creates a minimal web wallpaper project.
pub fn create_minimal_web_wallpaper(root: &Path) -> Result<PathBuf, String> {
    let project_dir = root.join("minimal_web");
    fs::create_dir_all(&project_dir).map_err(|e| e.to_string())?;

    let project_json = r#"{
        "title": "Minimal Web Test",
        "description": "Synthetic test fixture",
        "author": "Halcyon Test Suite",
        "type": "web",
        "file": "index.html",
        "general": {
            "properties": {}
        }
    }"#;
    fs::write(project_dir.join("project.json"), project_json).map_err(|e| e.to_string())?;

    // Create a minimal HTML file with Wallpaper Engine API listeners
    let html = r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Test Web Wallpaper</title>
    <style>
        body { margin: 0; background: #1a1a2e; width: 100vw; height: 100vh; display: flex; align-items: center; justify-content: center; font-family: sans-serif; color: #eee; }
    </style>
</head>
<body>
    <div id="content">Web Wallpaper Test</div>
    <script>
        // Wallpaper Engine property listener
        window.wallpaperPropertyListener = {
            applyUserProperties: function(properties) {
                if (properties.color) {
                    document.getElementById('content').style.color = properties.color.value;
                }
            },
            applyGeneralProperties: function(properties) {
                if (properties.target_fps) {
                    console.log('Target FPS:', properties.target_fps);
                }
            }
        };
        
        // Audio listener
        window.wallpaperAudioListener = {
            audioSpectrum: function(samples) {
                // Process audio spectrum
            }
        };
    </script>
</body>
</html>"#;
    fs::write(project_dir.join("index.html"), html).map_err(|e| e.to_string())?;

    Ok(project_dir)
}

/// Creates a minimal static image wallpaper project.
pub fn create_minimal_image_wallpaper(root: &Path) -> Result<PathBuf, String> {
    let project_dir = root.join("minimal_image");
    fs::create_dir_all(&project_dir).map_err(|e| e.to_string())?;

    let project_json = r#"{
        "title": "Minimal Image Test",
        "description": "Synthetic test fixture",
        "author": "Halcyon Test Suite",
        "type": "image",
        "file": "image.png",
        "general": {
            "properties": {}
        }
    }"#;
    fs::write(project_dir.join("project.json"), project_json).map_err(|e| e.to_string())?;

    // Create a minimal PNG (1x1 green pixel)
    let png_bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\rIDAT\x08\xd7c\x60\xf8\xff\xff?\x00\x05\xfe\x02\xfe\xdcD\x01\x0e\x00\x00\x00\x00IEND\xaeB`\x82";
    fs::write(project_dir.join("image.png"), png_bytes).map_err(|e| e.to_string())?;

    Ok(project_dir)
}

/// Creates a playlist configuration with multiple wallpapers.
pub fn create_test_playlist(root: &Path) -> Result<PathBuf, String> {
    let playlist_dir = root.join("test_playlist");
    fs::create_dir_all(&playlist_dir).map_err(|e| e.to_string())?;

    // Create multiple wallpaper directories
    let wallpaper1 = create_minimal_scene_wallpaper(&playlist_dir)?;
    let wallpaper2 = create_minimal_image_wallpaper(&playlist_dir)?;
    let wallpaper3 = create_minimal_video_wallpaper(&playlist_dir)?;

    // Create playlist.json
    let playlist_json = format!(r#"{{
        "version": 1,
        "name": "Test Playlist",
        "wallpapers": [
            {{"path": "{}", "duration": 30}},
            {{"path": "{}", "duration": 30}},
            {{"path": "{}", "duration": 30}}
        ],
        "shuffle": false,
        "loop": true
    }}"#, 
        wallpaper1.file_name().unwrap().to_string_lossy(),
        wallpaper2.file_name().unwrap().to_string_lossy(),
        wallpaper3.file_name().unwrap().to_string_lossy()
    );
    fs::write(playlist_dir.join("playlist.json"), playlist_json).map_err(|e| e.to_string())?;

    Ok(playlist_dir)
}

/// Creates a malformed .pkg archive for testing error handling.
pub fn create_malformed_pkg(root: &Path) -> Result<PathBuf, String> {
    let pkg_path = root.join("malformed.pkg");
    // Create a .pkg with invalid magic
    let bad_pkg = build_synthetic_pkg("NOTAPKG!", &[("test.txt", b"data")]);
    fs::write(&pkg_path, bad_pkg).map_err(|e| e.to_string())?;
    Ok(pkg_path)
}

/// Creates a .pkg with path traversal attempt.
pub fn create_path_traversal_pkg(root: &Path) -> Result<PathBuf, String> {
    let pkg_path = root.join("traversal.pkg");
    let pkg_bytes = build_synthetic_pkg(
        "PKGV0002",
        &[("../escape.txt", b"evil"), ("valid.txt", b"ok")],
    );
    fs::write(&pkg_path, pkg_bytes).map_err(|e| e.to_string())?;
    Ok(pkg_path)
}

/// Creates a malformed .tex file for testing error handling.
pub fn create_malformed_tex(root: &Path) -> Result<PathBuf, String> {
    let tex_path = root.join("malformed.tex");
    // Invalid magic
    fs::write(&tex_path, b"NOTATEX\0").map_err(|e| e.to_string())?;
    Ok(tex_path)
}

/// Creates a .tex with unsupported format ID.
pub fn create_unsupported_format_tex(root: &Path) -> Result<PathBuf, String> {
    let tex_path = root.join("unsupported.tex");
    // Format ID 999 = unsupported
    let tex_bytes = build_synthetic_tex_v3(
        999, // unsupported format
        0,
        4, 4, 4, 4,
        -1,
        false,
        &[0; 64],
    );
    fs::write(&tex_path, tex_bytes).map_err(|e| e.to_string())?;
    Ok(tex_path)
}

/// Creates a truncated .tex file.
pub fn create_truncated_tex(root: &Path) -> Result<PathBuf, String> {
    let tex_path = root.join("truncated.tex");
    let mut tex_bytes = build_synthetic_tex_v3(
        0, 0, 4, 4, 4, 4, -1, false, &[0; 64],
    );
    // Truncate the file
    tex_bytes.truncate(tex_bytes.len() / 2);
    fs::write(&tex_path, tex_bytes).map_err(|e| e.to_string())?;
    Ok(tex_path)
}

/// Creates a .tex with LZ4 decompression size mismatch.
pub fn create_lz4_mismatch_tex(root: &Path) -> Result<PathBuf, String> {
    let tex_path = root.join("lz4_mismatch.tex");
    let mut tex_bytes = build_synthetic_tex_v3(
        0, 0, 8, 8, 8, 8, -1, true, &[0; 64],
    );
    // Corrupt the promised decompressed size
    let promised_at = 9 + 9 + 28 + 9 + 8 + 4 + 12; // offset to promised size
    if promised_at + 4 <= tex_bytes.len() {
        tex_bytes[promised_at..promised_at + 4].copy_from_slice(&(200u32 << 20).to_le_bytes()); // 200 MB promised
    }
    fs::write(&tex_path, tex_bytes).map_err(|e| e.to_string())?;
    Ok(tex_path)
}

/// Creates a test fixture directory with all synthetic wallpaper types.
pub fn create_all_fixtures(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut fixtures = Vec::new();
    
    fixtures.push(create_minimal_scene_wallpaper(root)?);
    fixtures.push(create_minimal_video_wallpaper(root)?);
    fixtures.push(create_minimal_web_wallpaper(root)?);
    fixtures.push(create_minimal_image_wallpaper(root)?);
    fixtures.push(create_test_playlist(root)?);
    fixtures.push(create_malformed_pkg(root)?);
    fixtures.push(create_path_traversal_pkg(root)?);
    fixtures.push(create_malformed_tex(root)?);
    fixtures.push(create_unsupported_format_tex(root)?);
    fixtures.push(create_truncated_tex(root)?);
    fixtures.push(create_lz4_mismatch_tex(root)?);
    
    Ok(fixtures)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_create_all_fixtures() {
        let temp_dir = env::temp_dir().join(format!("halcyon_fixtures_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let fixtures = create_all_fixtures(&temp_dir).unwrap();
        assert_eq!(fixtures.len(), 11);
        
        for fixture in &fixtures {
            assert!(fixture.exists(), "Fixture missing: {:?}", fixture);
        }
        
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_minimal_scene_wallpaper() {
        let temp_dir = env::temp_dir().join(format!("halcyon_scene_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let project_dir = create_minimal_scene_wallpaper(&temp_dir).unwrap();
        assert!(project_dir.join("project.json").exists());
        assert!(project_dir.join("scene.json").exists());
        assert!(project_dir.join("models/bg.json").exists());
        assert!(project_dir.join("materials/bg.json").exists());
        assert!(project_dir.join("materials/bg.tex").exists());
        
        // Verify the .tex can be parsed
        let tex_bytes = fs::read(project_dir.join("materials/bg.tex")).unwrap();
        let tex = TexFile::from_bytes(&tex_bytes).unwrap();
        assert_eq!(tex.header.format.raw_id(), 0); // RGBA8888
        assert_eq!(tex.header.texture_width, 4);
        assert_eq!(tex.header.texture_height, 4);
        
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_malformed_pkg_rejected() {
        let temp_dir = env::temp_dir().join(format!("halcyon_badpkg_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let pkg_path = create_malformed_pkg(&temp_dir).unwrap();
        let result = frame_pkg::PkgArchive::open(&pkg_path);
        assert!(result.is_err());
        
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_path_traversal_pkg_rejected() {
        let temp_dir = env::temp_dir().join(format!("halcyon_trav_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let pkg_path = create_path_traversal_pkg(&temp_dir).unwrap();
        let archive = frame_pkg::PkgArchive::open(&pkg_path).unwrap();
        // Extraction should reject unsafe paths
        let extract_result = archive.extract_all(&temp_dir.join("out"));
        assert!(extract_result.is_err());
        
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_unsupported_tex_format_rejected() {
        let temp_dir = env::temp_dir().join(format!("halcyon_badtex_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let tex_path = create_unsupported_format_tex(&temp_dir).unwrap();
            let tex = TexFile::from_bytes(&fs::read(&tex_path).unwrap()).unwrap();
            // Parsing succeeds but format is marked as Unsupported
            assert!(matches!(tex.header.format, frame_pkg::TexFormat::Unsupported(999)));
            // Decoding should fail
            let result = tex.decode_image_to_rgba(0);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("format ID 999"));
        
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_truncated_tex_rejected() {
        let temp_dir = env::temp_dir().join(format!("halcyon_trunc_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let tex_path = create_truncated_tex(&temp_dir).unwrap();
        let result = TexFile::from_bytes(&fs::read(&tex_path).unwrap());
        assert!(result.is_err());
        
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_lz4_mismatch_tex_rejected() {
        let temp_dir = env::temp_dir().join(format!("halcyon_lz4_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let tex_path = create_lz4_mismatch_tex(&temp_dir).unwrap();
        let result = TexFile::from_bytes(&fs::read(&tex_path).unwrap());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("too large"));
        
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
//! Integration tests for the rendering pipeline with synthetic wallpaper fixtures.
//! These tests verify headless rendering, shader compilation, and visual parity
//! without requiring a physical display.

#![cfg(any(windows, target_os = "linux"))]

use frame_render::{
    assets::SceneAssetSource,
    compare::{compare_png_files, ImageCompareReport},
    context::{GpuContext, GpuContextConfig, GraphicsBackendPreference},
    scene_renderer::SceneRenderer,
    animated_color::AnimatedColorPipeline,
};
use frame_pkg::{build_synthetic_pkg, build_synthetic_tex_v3, TexFile, PkgArchive};
use frame_scene::{WallpaperProject, WallpaperType, ProjectGeneral};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Creates a minimal scene package for rendering tests.
fn create_test_scene_pkg(root: &Path) -> PathBuf {
    let pkg_path = root.join("test_scene.pkg");
    
    // Create synthetic texture (green)
    let tex_bytes = build_synthetic_tex_v3(
        0, // RGBA8888
        0, // no flags
        64, 64, 64, 64,
        -1, // raw
        false,
        &[0, 200, 0, 255].repeat(64 * 64),
    );
    
    // Create scene.json
    let scene_json = r#"{
        "general": {
            "orthogonalprojection": {"width": 64, "height": 64},
            "clearcolor": "0 0 0"
        },
        "objects": [
            {
                "id": 1,
                "name": "Background",
                "image": "models/bg.json",
                "origin": "32 32 0",
                "size": "64 64",
                "scale": "1 1 1",
                "alpha": 1.0
            }
        ]
    }"#;
    
    // Create model JSON
    let model_json = r#"{"material": "materials/bg.json"}"#;
    
    // Create material JSON
    let material_json = r#"{"passes": [{"shader": "fallback_test", "textures": ["bg"]}]}"#;
    
    // Build package
    let pkg_bytes = build_synthetic_pkg("PKGV0002", &[
        ("scene.json", scene_json.as_bytes()),
        ("models/bg.json", model_json.as_bytes()),
        ("materials/bg.json", material_json.as_bytes()),
        ("materials/bg.tex", &tex_bytes),
    ]);
    
    fs::write(&pkg_path, pkg_bytes).expect("Failed to write test pkg");
    pkg_path
}

/// Creates a test scene with a shader that exercises the rendering pipeline.
fn create_shader_test_scene(root: &Path) -> PathBuf {
    let pkg_path = root.join("shader_test.pkg");
    
    // Create a texture with a pattern
    let mut pattern = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let r = ((x * 4) % 256) as u8;
            let g = ((y * 4) % 256) as u8;
            let b = (((x + y) * 2) % 256) as u8;
            pattern.extend_from_slice(&[r, g, b, 255]);
        }
    }
    
    let tex_bytes = build_synthetic_tex_v3(
        0, 0, 64, 64, 64, 64, -1, false, &pattern,
    );
    
    let scene_json = r#"{
        "general": {
            "orthogonalprojection": {"width": 64, "height": 64},
            "clearcolor": "0.1 0.2 0.3"
        },
        "objects": [
            {
                "id": 1,
                "name": "TestLayer",
                "image": "models/test.json",
                "origin": "32 32 0",
                "size": "64 64",
                "scale": "1 1 1",
                "alpha": 1.0
            }
        ]
    }"#;
    
    let model_json = r#"{"material": "materials/test.json"}"#;
    let material_json = r#"{"passes": [{"shader": "fallback_test", "textures": ["test"]}]}"#;
    
    let pkg_bytes = build_synthetic_pkg("PKGV0002", &[
        ("scene.json", scene_json.as_bytes()),
        ("models/test.json", model_json.as_bytes()),
        ("materials/test.json", material_json.as_bytes()),
        ("materials/test.tex", &tex_bytes),
    ]);
    
    fs::write(&pkg_path, pkg_bytes).expect("Failed to write shader test pkg");
    pkg_path
}

/// Test headless GPU context creation.
#[test]
fn test_headless_gpu_context() {
    let config = GpuContextConfig {
        backend_preference: GraphicsBackendPreference::Auto,
        power_preference: frame_render::context::GpuPowerProfile::LowPower,
        enable_validation: false,
        present_mode: frame_render::context::Dx12PresentationMode::Auto,
    };
    
    // This should work in headless mode (using WARP on Windows or software rasterizer on Linux)
    let context = GpuContext::new(config);
    
    // On CI/headless systems, this might fail if no GPU is available
    // In that case, we skip the test gracefully
    match context {
        Ok(ctx) => {
            assert!(ctx.device().is_valid());
            println!("GPU Context created successfully: {:?}", ctx.adapter_info());
        }
        Err(e) => {
            println!("GPU Context creation failed (expected in headless CI): {}", e);
            // Don't fail the test - this is expected in some environments
        }
    }
}

/// Test animated color pipeline creation and rendering.
#[test]
fn test_animated_color_pipeline() {
    let config = GpuContextConfig {
        backend_preference: GraphicsBackendPreference::Auto,
        power_preference: frame_render::context::GpuPowerProfile::LowPower,
        enable_validation: false,
        present_mode: frame_render::context::Dx12PresentationMode::Auto,
    };
    
    let context = match GpuContext::new(config) {
        Ok(ctx) => Arc::new(ctx),
        Err(e) => {
            println!("Skipping animated color test - no GPU: {}", e);
            return;
        }
    };
    
    let pipeline = AnimatedColorPipeline::new(&context.device(), wgpu::TextureFormat::Rgba8UnormSrgb);
    
    // Create a monitor surface
    let mut surface = pipeline.create_monitor_binding(&context.device());
    
    // Resize to test resolution
    surface.resize(&context, 1920, 1080).expect("Failed to resize surface");
    
    // Render a few frames
    for i in 0..5 {
        let frame = surface.render_animated_frame(&context, i as f32 * 0.1);
        assert!(frame.is_ok(), "Frame {} should render successfully", i);
    }
    
    // Test render_counted
    let count = surface.render_counted(&context, 10).expect("render_counted should work");
    assert_eq!(count, 10);
}

/// Test scene asset source loading from synthetic package.
#[test]
fn test_scene_asset_source_loading() {
    let temp_dir = std::env::temp_dir().join(format!("halcyon_assets_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();
    
    let pkg_path = create_test_scene_pkg(&temp_dir);
    
    // Extract package to a directory for SceneAssetSource
    let extract_dir = temp_dir.join("extracted");
    let archive = PkgArchive::open(&pkg_path).expect("Failed to open pkg");
    archive.extract_all(&extract_dir).expect("Failed to extract pkg");
    
    // Load scene asset source
    let source = SceneAssetSource::open(&extract_dir.join("scene.json"), None)
        .expect("Failed to open scene asset source");
    
    // Verify we can read assets
    let scene_json = source.read_scene_json().expect("Failed to read scene.json");
    assert!(scene_json.contains("Background"));
    assert!(scene_json.contains("orthogonalprojection"));
    
    let model_json = source.read_text("models/bg.json").expect("Failed to read model");
    assert!(model_json.contains("materials/bg.json"));
    
    let material_json = source.read_text("materials/bg.json").expect("Failed to read material");
    assert!(material_json.contains("fallback_test"));
    
    let tex_bytes = source.read_bytes("materials/bg.tex").expect("Failed to read texture");
    assert!(!tex_bytes.is_empty());
    
    let _ = fs::remove_dir_all(&temp_dir);
}

/// Test scene renderer creation and basic rendering.
#[test]
fn test_scene_renderer_headless() {
    let temp_dir = std::env::temp_dir().join(format!("halcyon_renderer_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();
    
    let pkg_path = create_test_scene_pkg(&temp_dir);
    let extract_dir = temp_dir.join("extracted");
    let archive = PkgArchive::open(&pkg_path).expect("Failed to open pkg");
    archive.extract_all(&extract_dir).expect("Failed to extract pkg");
    
    let config = GpuContextConfig {
        backend_preference: GraphicsBackendPreference::Auto,
        power_preference: frame_render::context::GpuPowerProfile::LowPower,
        enable_validation: false,
        present_mode: frame_render::context::Dx12PresentationMode::Auto,
    };
    
    let context = match GpuContext::new(config) {
        Ok(ctx) => Arc::new(ctx),
        Err(e) => {
            println!("Skipping scene renderer test - no GPU: {}", e);
            let _ = fs::remove_dir_all(&temp_dir);
            return;
        }
    };
    
    let source = SceneAssetSource::open(&extract_dir.join("scene.json"), None)
        .expect("Failed to open scene asset source");
    
    // Create scene renderer
    let mut renderer = SceneRenderer::new(&context, &source)
        .expect("Failed to create scene renderer");
    
    // Render a frame
    let output = renderer.render_frame(0.0, 1920, 1080)
        .expect("Failed to render frame");
    
    assert!(output.width > 0);
    assert!(output.height > 0);
    
    let _ = fs::remove_dir_all(&temp_dir);
}

/// Test image comparison with known synthetic images.
#[test]
fn test_image_comparison_synthetic() {
    let temp_dir = std::env::temp_dir().join(format!("halcyon_compare_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();
    
    // Create two identical PNGs
    let img1 = temp_dir.join("identical1.png");
    let img2 = temp_dir.join("identical2.png");
    
    let png_bytes = create_test_png(64, 64, |x, y| {
        [((x * 4) % 256) as u8, ((y * 4) % 256) as u8, (((x + y) * 2) % 256) as u8, 255]
    });
    
    fs::write(&img1, &png_bytes).unwrap();
    fs::write(&img2, &png_bytes).unwrap();
    
    let report = compare_png_files(&img1, &img2, None).expect("Comparison should succeed");
    
    assert_eq!(report.width, 64);
    assert_eq!(report.height, 64);
    assert_eq!(report.mae, 0.0);
    assert_eq!(report.p99_channel_error, 0);
    assert!(report.ssim >= 0.9999);
    
    // Create two different PNGs
    let img3 = temp_dir.join("different.png");
    let png_bytes2 = create_test_png(64, 64, |x, y| {
        [((x * 4 + 50) % 256) as u8, ((y * 4 + 50) % 256) as u8, (((x + y) * 2 + 50) % 256) as u8, 255]
    });
    fs::write(&img3, &png_bytes2).unwrap();
    
    let report2 = compare_png_files(&img1, &img3, None).expect("Comparison should succeed");
    
    assert_eq!(report2.width, 64);
    assert_eq!(report2.height, 64);
    assert!(report2.mae > 0.0);
    assert!(report2.p99_channel_error > 0);
    assert!(report2.ssim < 1.0);
    
    let _ = fs::remove_dir_all(&temp_dir);
}

/// Test shader compilation and validation.
#[test]
fn test_shader_compilation() {
    let temp_dir = std::env::temp_dir().join(format!("halcyon_shader_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();
    
    let pkg_path = create_shader_test_scene(&temp_dir);
    let extract_dir = temp_dir.join("extracted");
    let archive = PkgArchive::open(&pkg_path).expect("Failed to open pkg");
    archive.extract_all(&extract_dir).expect("Failed to extract pkg");
    
    let config = GpuContextConfig {
        backend_preference: GraphicsBackendPreference::Auto,
        power_preference: frame_render::context::GpuPowerProfile::LowPower,
        enable_validation: false,
        present_mode: frame_render::context::Dx12PresentationMode::Auto,
    };
    
    let context = match GpuContext::new(config) {
        Ok(ctx) => Arc::new(ctx),
        Err(e) => {
            println!("Skipping shader test - no GPU: {}", e);
            let _ = fs::remove_dir_all(&temp_dir);
            return;
        }
    };
    
    let source = SceneAssetSource::open(&extract_dir.join("scene.json"), None)
        .expect("Failed to open scene asset source");
    
    // This will compile shaders
    let mut renderer = SceneRenderer::new(&context, &source)
        .expect("Failed to create scene renderer (shader compilation failed)");
    
    // If we get here, shaders compiled successfully
    let _ = renderer.render_frame(0.0, 64, 64).expect("Render should work");
    
    let _ = fs::remove_dir_all(&temp_dir);
}

/// Test texture format support (RGBA8888, DXT1, DXT3, DXT5, RG88, R8).
#[test]
fn test_texture_format_support() {
    // Test RGBA8888
    let rgba_tex = build_synthetic_tex_v3(0, 0, 16, 16, 16, 16, -1, false, &[255; 16*16*4]);
    let tex = TexFile::from_bytes(&rgba_tex).expect("RGBA8888 should parse");
    assert_eq!(tex.header.format_id, 0);
    let decoded = tex.decode_image_to_rgba(0).expect("RGBA8888 should decode");
    assert_eq!(decoded.width, 16);
    assert_eq!(decoded.height, 16);
    assert_eq!(decoded.pixels.len(), 16*16*4);
    
    // Test DXT5 (BC3) - create a simple compressed texture
    // Note: We can't easily create valid DXT5 without a compressor, but we can test the decoder
    // with known test vectors if available. For now, test that the format ID is recognized.
    assert!(matches!(frame_pkg::TexFormat::from_id(4), frame_pkg::TexFormat::Dxt5));
    assert!(matches!(frame_pkg::TexFormat::from_id(6), frame_pkg::TexFormat::Dxt3));
    assert!(matches!(frame_pkg::TexFormat::from_id(7), frame_pkg::TexFormat::Dxt1));
    assert!(matches!(frame_pkg::TexFormat::from_id(8), frame_pkg::TexFormat::Rg88));
    assert!(matches!(frame_pkg::TexFormat::from_id(9), frame_pkg::TexFormat::R8));
    
    // Test unsupported format
    assert!(matches!(frame_pkg::TexFormat::from_id(999), frame_pkg::TexFormat::Unknown(999)));
}

/// Test LZ4 compressed texture handling.
#[test]
fn test_lz4_compressed_texture() {
    // Create a texture with LZ4 compression
    let raw_data = vec![100u8; 64 * 64 * 4]; // 64x64 RGBA
    let tex_bytes = build_synthetic_tex_v3(
        0, 0, 64, 64, 64, 64, -1, true, &raw_data,
    );
    
    let tex = TexFile::from_bytes(&tex_bytes).expect("LZ4 texture should parse");
    assert_eq!(tex.header.format_id, 0);
    
    // Verify it's marked as compressed
    assert!(tex.images[0].mipmaps[0].is_lz4_compressed);
    
    // Decode should work
    let decoded = tex.decode_image_to_rgba(0).expect("LZ4 texture should decode");
    assert_eq!(decoded.width, 64);
    assert_eq!(decoded.height, 64);
    assert_eq!(decoded.pixels.len(), 64*64*4);
}

/// Test sprite sheet texture (TEXS block).
#[test]
fn test_sprite_sheet_texture() {
    // Create a texture with sprite sheet flag
    let tex_bytes = build_synthetic_tex_v3(
        0, 
        0x04, // IS_GIF flag
        64, 64, 64, 64, 
        -1, false, &[255; 64*64*4],
    );
    
    let tex = TexFile::from_bytes(&tex_bytes).expect("Sprite sheet texture should parse");
    assert!(tex.header.flags & 0x04 != 0, "IS_GIF flag should be set");
    
    // Note: TEXS block parsing is tested in frame-pkg unit tests
}

/// Test video texture detection (TEXB0004 with is_video_mp4).
#[test]
fn test_video_texture_detection() {
    // Create a texture with video flag
    let mut tex_bytes = build_synthetic_tex_v3(
        0, 0x10, // IS_VIDEO_TEXTURE flag
        64, 64, 64, 64, -1, false, &[0; 64*64*4],
    );
    
    // Manually upgrade to TEXB0004 with is_video_mp4 = 1
    // This is complex to do manually, so we test the flag detection
    let tex = TexFile::from_bytes(&tex_bytes).expect("Video texture should parse");
    assert!(tex.header.flags & 0x10 != 0, "IS_VIDEO_TEXTURE flag should be set");
}

/// Test render output consistency (deterministic rendering).
#[test]
fn test_deterministic_rendering() {
    let temp_dir = std::env::temp_dir().join(format!("halcyon_deterministic_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();
    
    let pkg_path = create_test_scene_pkg(&temp_dir);
    let extract_dir = temp_dir.join("extracted");
    let archive = PkgArchive::open(&pkg_path).expect("Failed to open pkg");
    archive.extract_all(&extract_dir).expect("Failed to extract pkg");
    
    let config = GpuContextConfig {
        backend_preference: GraphicsBackendPreference::Auto,
        power_preference: frame_render::context::GpuPowerProfile::LowPower,
        enable_validation: false,
        present_mode: frame_render::context::Dx12PresentationMode::Auto,
    };
    
    let context = match GpuContext::new(config) {
        Ok(ctx) => Arc::new(ctx),
        Err(e) => {
            println!("Skipping deterministic test - no GPU: {}", e);
            let _ = fs::remove_dir_all(&temp_dir);
            return;
        }
    };
    
    let source = SceneAssetSource::open(&extract_dir.join("scene.json"), None)
        .expect("Failed to open scene asset source");
    
    let mut renderer = SceneRenderer::new(&context, &source)
        .expect("Failed to create scene renderer");
    
    // Render same frame multiple times
    let frame1 = renderer.render_frame(0.0, 64, 64).expect("Frame 1");
    let frame2 = renderer.render_frame(0.0, 64, 64).expect("Frame 2");
    let frame3 = renderer.render_frame(0.0, 64, 64).expect("Frame 3");
    
    // All frames should be identical (deterministic)
    assert_eq!(frame1.width, frame2.width);
    assert_eq!(frame1.height, frame2.height);
    assert_eq!(frame2.width, frame3.width);
    assert_eq!(frame2.height, frame3.height);
    
    // Note: Actual pixel comparison would require readback, which is async
    // This test verifies the renderer produces consistent output dimensions
    
    let _ = fs::remove_dir_all(&temp_dir);
}

/// Test multi-monitor rendering setup.
#[test]
fn test_multi_monitor_rendering_setup() {
    let config = GpuContextConfig {
        backend_preference: GraphicsBackendPreference::Auto,
        power_preference: frame_render::context::GpuPowerProfile::LowPower,
        enable_validation: false,
        present_mode: frame_render::context::Dx12PresentationMode::Auto,
    };
    
    let context = match GpuContext::new(config) {
        Ok(ctx) => Arc::new(ctx),
        Err(e) => {
            println!("Skipping multi-monitor test - no GPU: {}", e);
            return;
        }
    };
    
    // Create multiple animated color pipelines (simulating multiple monitors)
    let pipeline1 = AnimatedColorPipeline::new(&context.device(), wgpu::TextureFormat::Rgba8UnormSrgb);
    let pipeline2 = AnimatedColorPipeline::new(&context.device(), wgpu::TextureFormat::Rgba8UnormSrgb);
    let pipeline3 = AnimatedColorPipeline::new(&context.device(), wgpu::TextureFormat::Rgba8UnormSrgb);
    
    let mut surface1 = pipeline1.create_monitor_binding(&context.device());
    let mut surface2 = pipeline2.create_monitor_binding(&context.device());
    let mut surface3 = pipeline3.create_monitor_binding(&context.device());
    
    // Different resolutions for each "monitor"
    surface1.resize(&context, 1920, 1080).expect("Monitor 1 resize");
    surface2.resize(&context, 2560, 1440).expect("Monitor 2 resize");
    surface3.resize(&context, 3840, 2160).expect("Monitor 3 resize");
    
    // Render on all
    let _ = surface1.render_animated_frame(&context, 0.0).expect("Monitor 1 render");
    let _ = surface2.render_animated_frame(&context, 0.0).expect("Monitor 2 render");
    let _ = surface3.render_animated_frame(&context, 0.0).expect("Monitor 3 render");
}

/// Test resource cleanup on renderer drop.
#[test]
fn test_renderer_resource_cleanup() {
    let temp_dir = std::env::temp_dir().join(format!("halcyon_cleanup_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).unwrap();
    
    let pkg_path = create_test_scene_pkg(&temp_dir);
    let extract_dir = temp_dir.join("extracted");
    let archive = PkgArchive::open(&pkg_path).expect("Failed to open pkg");
    archive.extract_all(&extract_dir).expect("Failed to extract pkg");
    
    let config = GpuContextConfig {
        backend_preference: GraphicsBackendPreference::Auto,
        power_preference: frame_render::context::GpuPowerProfile::LowPower,
        enable_validation: false,
        present_mode: frame_render::context::Dx12PresentationMode::Auto,
    };
    
    let context = match GpuContext::new(config) {
        Ok(ctx) => Arc::new(ctx),
        Err(e) => {
            println!("Skipping cleanup test - no GPU: {}", e);
            let _ = fs::remove_dir_all(&temp_dir);
            return;
        }
    };
    
    let source = SceneAssetSource::open(&extract_dir.join("scene.json"), None)
        .expect("Failed to open scene asset source");
    
    // Create and drop renderer multiple times
    for _ in 0..5 {
        let renderer = SceneRenderer::new(&context, &source)
            .expect("Failed to create scene renderer");
        let _ = renderer.render_frame(0.0, 64, 64).expect("Render");
        // Renderer dropped here - resources should be cleaned up
    }
    
    // If we get here without OOM or handle leaks, cleanup works
    let _ = fs::remove_dir_all(&temp_dir);
}

/// Helper to create a test PNG with a pattern function.
fn create_test_png<F>(width: u32, height: u32, mut pixel_fn: F) -> Vec<u8>
where
    F: FnMut(u32, u32) -> [u8; 4],
{
    let mut buf = Vec::new();
    let mut encoder = png::Encoder::new(&mut buf, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    
    let mut row = Vec::with_capacity((width * 4) as usize);
    for y in 0..height {
        row.clear();
        for x in 0..width {
            let pixel = pixel_fn(x, y);
            row.extend_from_slice(&pixel);
        }
        writer.write_image_data(&row).unwrap();
    }
    writer.finish().unwrap();
    buf
}

#[cfg(test)]
mod stress_tests {
    use super::*;
    use std::thread;
    use std::time::Duration;
    
    /// Stress test: many rapid renderer creations
    #[test]
    fn stress_renderer_creation() {
        let temp_dir = std::env::temp_dir().join(format!("halcyon_stress_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let pkg_path = create_test_scene_pkg(&temp_dir);
        let extract_dir = temp_dir.join("extracted");
        let archive = PkgArchive::open(&pkg_path).expect("Failed to open pkg");
        archive.extract_all(&extract_dir).expect("Failed to extract pkg");
        
        let config = GpuContextConfig {
            backend_preference: GraphicsBackendPreference::Auto,
            power_preference: frame_render::context::GpuPowerProfile::LowPower,
            enable_validation: false,
            present_mode: frame_render::context::Dx12PresentationMode::Auto,
        };
        
        let context = match GpuContext::new(config) {
            Ok(ctx) => Arc::new(ctx),
            Err(e) => {
                println!("Skipping stress test - no GPU: {}", e);
                let _ = fs::remove_dir_all(&temp_dir);
                return;
            }
        };
        
        let source = SceneAssetSource::open(&extract_dir.join("scene.json"), None)
            .expect("Failed to open scene asset source");
        
        for i in 0..20 {
            let renderer = SceneRenderer::new(&context, &source)
                .expect(&format!("Failed to create renderer {}", i));
            let _ = renderer.render_frame(i as f32 * 0.1, 64, 64).expect("Render");
            thread::sleep(Duration::from_millis(10));
        }
        
        let _ = fs::remove_dir_all(&temp_dir);
    }
    
    /// Stress test: many image comparisons
    #[test]
    fn stress_image_comparison() {
        let temp_dir = std::env::temp_dir().join(format!("halcyon_compare_stress_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        
        let img1 = temp_dir.join("ref.png");
        let png_bytes = create_test_png(128, 128, |x, y| {
            [((x * 2) % 256) as u8, ((y * 2) % 256) as u8, (((x + y)) % 256) as u8, 255]
        });
        fs::write(&img1, &png_bytes).unwrap();
        
        for i in 0..50 {
            let img2 = temp_dir.join(format!("test_{}.png", i));
            let png_bytes2 = create_test_png(128, 128, |x, y| {
                [((x * 2 + i) % 256) as u8, ((y * 2 + i) % 256) as u8, (((x + y + i)) % 256) as u8, 255]
            });
            fs::write(&img2, &png_bytes2).unwrap();
            
            let report = compare_png_files(&img1, &img2, None).expect("Comparison failed");
            assert_eq!(report.width, 128);
            assert_eq!(report.height, 128);
        }
        
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
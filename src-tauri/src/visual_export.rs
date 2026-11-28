use crate::db::Result;
use std::{
    io::{Cursor, Write},
    path::Path,
};
use tauri::ipc::{InvokeBody, Request};
use tauri_plugin_dialog::DialogExt;

const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_WIDTH: u32 = 1280;
const MAX_HEIGHT: u32 = 1024;

fn normalize_png(bytes: &[u8]) -> Result<Vec<u8>> {
    if bytes.len() > MAX_BYTES {
        return Err("The PNG exceeds the export size limit.".into());
    }
    let invalid = |_| "The visual did not produce a valid PNG.";
    let mut image =
        png::Decoder::new_with_limits(Cursor::new(bytes), png::Limits { bytes: MAX_BYTES })
            .read_info()
            .map_err(invalid)?;
    let info = image.info();
    if !(1..=MAX_WIDTH).contains(&info.width)
        || !(1..=MAX_HEIGHT).contains(&info.height)
        || !matches!(info.color_type, png::ColorType::Rgb | png::ColorType::Rgba)
        || info.bit_depth != png::BitDepth::Eight
        || info.animation_control.is_some()
    {
        return Err("The PNG size or format is unsupported.".into());
    }
    let mut pixels = vec![
        0;
        image
            .output_buffer_size()
            .ok_or("Invalid PNG dimensions.")?
    ];
    let frame = image.next_frame(&mut pixels).map_err(invalid)?;
    image.finish().map_err(invalid)?;

    // Publish pixels only. Incoming metadata is intentionally excluded.
    let mut output = Vec::new();
    let mut encoder = png::Encoder::new(&mut output, frame.width, frame.height);
    encoder.set_color(frame.color_type);
    encoder.set_depth(frame.bit_depth);
    let invalid_output = |_| "The visual could not be encoded.";
    let mut writer = encoder.write_header().map_err(invalid_output)?;
    writer
        .write_image_data(&pixels[..frame.buffer_size()])
        .map_err(invalid_output)?;
    writer.finish().map_err(invalid_output)?;
    Ok(output)
}

fn write_new_png(path: &Path, png: &[u8]) -> Result<()> {
    if !path.is_absolute()
        || !path
            .extension()
            .and_then(|suffix| suffix.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        return Err("Choose a local .png destination.".into());
    }
    let directory = path.parent().ok_or("Choose a local folder.")?;
    let mut staged = tempfile::NamedTempFile::new_in(directory)
        .map_err(|_| "Could not create the PNG in this folder.")?;
    staged
        .write_all(png)
        .and_then(|()| staged.as_file().sync_all())
        .map_err(|_| "The PNG could not be written.")?;
    staged.persist_noclobber(path).map_err(|error| {
        if error.error.kind() == std::io::ErrorKind::AlreadyExists {
            "Choose a new file name. PNG export keeps existing files."
        } else {
            "The PNG could not be saved."
        }
    })?;
    Ok(())
}

#[tauri::command]
pub async fn save_visual_png(app: tauri::AppHandle, request: Request<'_>) -> Result<bool> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("PNG export requires a binary image.".into());
    };
    let png = normalize_png(bytes)?;
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Save visual step")
        .set_file_name("continuum-diagram.png")
        .add_filter("PNG image", &["png"])
        .save_file(move |file| {
            let _ = send.send(file);
        });
    let Some(file) = receive
        .await
        .map_err(|_| "The save dialog closed unexpectedly.")?
    else {
        return Ok(false);
    };
    let path = file
        .into_path()
        .map_err(|_| "Choose a local .png destination.")?;
    tauri::async_runtime::spawn_blocking(move || write_new_png(&path, &png))
        .await
        .map_err(|_| "The PNG save could not finish.")??;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(width: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, width, 1);
        encoder.set_color(png::ColorType::Rgb);
        encoder
            .add_text_chunk("Comment".into(), "fixture metadata".into())
            .unwrap();
        let mut output = encoder.write_header().unwrap();
        output
            .write_image_data(&vec![57; width as usize * 3])
            .unwrap();
        output.finish().unwrap();
        bytes
    }

    #[test]
    fn normalized_image_preserves_pixels_and_removes_metadata() {
        let raw = fixture(5);
        assert!(raw
            .windows(b"fixture metadata".len())
            .any(|part| part == b"fixture metadata"));
        let normalized = normalize_png(&raw).unwrap();
        let mut png = png::Decoder::new(Cursor::new(normalized))
            .read_info()
            .unwrap();
        assert!(png.info().uncompressed_latin1_text.is_empty());
        let mut pixels = vec![0; 15];
        let frame = png.next_frame(&mut pixels).unwrap();
        assert_eq!((frame.width, frame.height), (5, 1));
        assert_eq!(pixels, vec![57; 15]);
        assert!(normalize_png(&raw[..raw.len() - 12]).is_err());
        assert!(normalize_png(&fixture(MAX_WIDTH + 1)).is_err());
    }

    #[test]
    fn save_preserves_existing_files_and_never_follows_destination_links() {
        let directory = tempfile::tempdir().unwrap();
        let png = normalize_png(&fixture(6)).unwrap();
        let path = directory.path().join("test.png");
        write_new_png(&path, &png).unwrap();
        assert!(write_new_png(&path, &fixture(7)).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), png);
        assert!(write_new_png(&directory.path().join("invalid.jpg"), &png).is_err());
        #[cfg(unix)]
        {
            let uncreated = directory.path().join("must-not-exist.png");
            let link = directory.path().join("link.png");
            std::os::unix::fs::symlink(&uncreated, &link).unwrap();
            assert!(write_new_png(&link, &png).is_err());
            assert!(!uncreated.exists());
        }
    }
}

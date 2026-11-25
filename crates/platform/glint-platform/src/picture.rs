// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Pictures read and scaled down by Windows' own decoders (WIC): any format
//! Windows opens.

use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, GUID_WICPixelFormat32bppRGBA,
    IWICBitmapDecoder, IWICBitmapSource, IWICFormatConverter, IWICImagingFactory, IWICPalette,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::core::{GUID, Interface};

use crate::text::{pcwstr, wide};

/// The pixels of a picture, straight RGBA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The first frame of a file, its longest side at most `side`.
pub fn from_file(path: &str, side: u32) -> Option<Picture> {
    let file = wide(path);
    let wic = factory()?;
    unsafe {
        let decoder = wic
            .CreateDecoderFromFilename(
                pcwstr(&file),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )
            .ok()?;
        scaled(&wic, &decoder, side)
    }
}

/// The first frame of a picture file's bytes.
pub fn from_bytes(bytes: &[u8], side: u32) -> Option<Picture> {
    let wic = factory()?;
    unsafe {
        let stream = wic.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = wic
            .CreateDecoderFromStream(
                &stream,
                std::ptr::null::<GUID>(),
                WICDecodeMetadataCacheOnDemand,
            )
            .ok()?;
        scaled(&wic, &decoder, side)
    }
}

fn factory() -> Option<IWICImagingFactory> {
    crate::winrt::multithreaded();
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok()
}

unsafe fn scaled(
    wic: &IWICImagingFactory,
    decoder: &IWICBitmapDecoder,
    side: u32,
) -> Option<Picture> {
    unsafe {
        let frame = decoder.GetFrame(0).ok()?;
        let (mut w, mut h) = (0u32, 0u32);
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 {
            return None;
        }
        let convert = |src: &IWICBitmapSource, to: &GUID| -> Option<IWICFormatConverter> {
            let c = wic.CreateFormatConverter().ok()?;
            c.Initialize(
                src,
                to,
                WICBitmapDitherTypeNone,
                None::<&IWICPalette>,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
            Some(c)
        };
        // The scaler takes premultiplied BGRA (not a GIF's palette), and hands
        // back what suits it: the conversion to straight RGBA comes last.
        let native = convert(&frame.cast().ok()?, &GUID_WICPixelFormat32bppPBGRA)?;
        let k = (f64::from(side) / f64::from(w.max(h))).min(1.0);
        let fit = |v: u32| ((f64::from(v) * k).round() as u32).max(1);
        let (width, height) = (fit(w), fit(h));
        let small = wic.CreateBitmapScaler().ok()?;
        small
            .Initialize(&native, width, height, WICBitmapInterpolationModeFant)
            .ok()?;
        let out = convert(&small.cast().ok()?, &GUID_WICPixelFormat32bppRGBA)?;
        let mut rgba = vec![0u8; width as usize * height as usize * 4];
        out.CopyPixels(std::ptr::null(), width * 4, &mut rgba)
            .ok()?;
        Some(Picture {
            width,
            height,
            rgba,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2x2 BMP: red, green / blue, white.
    const BMP: [u8; 70] = [
        b'B', b'M', 70, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0, 1,
        0, 24, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
        255, 0, 0, 255, 255, 255, 0, 0, // the bottom row comes first, in BGR
        0, 0, 255, 0, 255, 0, 0, 0,
    ];

    #[test]
    fn bytes_are_decoded_and_never_enlarged() {
        let p = from_bytes(&BMP, 100).unwrap();
        assert_eq!((p.width, p.height), (2, 2));
        assert_eq!(p.rgba[..8], [255, 0, 0, 255, 0, 255, 0, 255]);
        let small = from_bytes(&BMP, 1).unwrap();
        assert_eq!((small.width, small.height), (1, 1));
    }

    #[test]
    fn what_is_no_picture_gives_nothing() {
        assert_eq!(from_bytes(b"hello", 10), None);
        assert_eq!(from_file(r"C:\definitely\not\here.jpg", 10), None);
    }
}

use std::io::Cursor;

use crisol_core::{CodeTerm, CrisolError};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, metadata::Orientation};

use super::MimeSniffer;
use crate::OrmError;

/// A decoded image ready to be scaled, like Odoo's `ImageProcess`: only PNG,
/// JPEG, GIF and WebP are accepted (recognized from the content), images
/// above `MAX_PIXELS` are refused before being decoded, and the EXIF
/// orientation is applied. Scaling keeps the aspect ratio, never enlarges,
/// and returns the original bytes when nothing has to change.
pub struct ImageProcessor {
    original: Vec<u8>,
    format: ImageFormat,
    image: DynamicImage,
    reoriented: bool,
}

impl ImageProcessor {
    /// Odoo's `IMAGE_MAX_RESOLUTION`: 50 megapixels.
    pub const MAX_PIXELS: u64 = 50_000_000;
    /// Quality of scaled JPEG images, as Odoo's default.
    pub const JPEG_QUALITY: u8 = 95;
    pub const ACCEPTED_MIMETYPES: [&'static str; 4] = [
        MimeSniffer::PNG,
        MimeSniffer::JPEG,
        MimeSniffer::GIF,
        MimeSniffer::WEBP,
    ];

    pub const NOT_AN_IMAGE: CodeTerm = CodeTerm::new(
        "base",
        "This file is not an image Crisol accepts: use a PNG, JPEG, GIF or WebP image.",
        file!(),
    );
    pub const TOO_MANY_PIXELS: CodeTerm = CodeTerm::new(
        "base",
        "This image is too large (above 50 megapixels): reduce its size.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::NOT_AN_IMAGE, Self::TOO_MANY_PIXELS];

    /// Decodes the content, refusing anything but an accepted, readable image.
    pub fn open(content: &[u8]) -> Result<Self, OrmError> {
        let format = match MimeSniffer::detect(content, None) {
            MimeSniffer::PNG => ImageFormat::Png,
            MimeSniffer::JPEG => ImageFormat::Jpeg,
            MimeSniffer::GIF => ImageFormat::Gif,
            MimeSniffer::WEBP => ImageFormat::WebP,
            _ => return Err(Self::refusal(Self::NOT_AN_IMAGE)),
        };
        let mut probe = ImageReader::with_format(Cursor::new(content), format);
        probe.no_limits();
        let (width, height) = probe
            .into_dimensions()
            .map_err(|_| Self::refusal(Self::NOT_AN_IMAGE))?;
        if u64::from(width) * u64::from(height) > Self::MAX_PIXELS {
            return Err(Self::refusal(Self::TOO_MANY_PIXELS));
        }
        let mut decoder = ImageReader::with_format(Cursor::new(content), format)
            .into_decoder()
            .map_err(|_| Self::refusal(Self::NOT_AN_IMAGE))?;
        let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let mut image =
            DynamicImage::from_decoder(decoder).map_err(|_| Self::refusal(Self::NOT_AN_IMAGE))?;
        image.apply_orientation(orientation);
        Ok(Self {
            original: content.to_vec(),
            format,
            image,
            reoriented: orientation != Orientation::NoTransforms,
        })
    }

    pub fn width(&self) -> u32 {
        self.image.width()
    }

    pub fn height(&self) -> u32 {
        self.image.height()
    }

    /// The MIME type of the image (and of every scaled copy).
    pub fn mimetype(&self) -> &'static str {
        self.format.to_mime_type()
    }

    /// The image scaled down to fit `max_width` × `max_height` (0: no bound),
    /// in its own format; the original bytes when it already fits.
    pub fn fit(&self, max_width: u32, max_height: u32) -> Result<Vec<u8>, OrmError> {
        let bound = |limit: u32| if limit == 0 { u32::MAX } else { limit };
        let (max_width, max_height) = (bound(max_width), bound(max_height));
        let fits = self.width() <= max_width && self.height() <= max_height;
        if fits && !self.reoriented {
            return Ok(self.original.clone());
        }
        let scaled = if fits {
            self.image.clone()
        } else {
            self.image
                .resize(max_width, max_height, FilterType::Lanczos3)
        };
        self.encode(&scaled)
    }

    fn encode(&self, image: &DynamicImage) -> Result<Vec<u8>, OrmError> {
        let mut output = Cursor::new(Vec::new());
        let encoded = match self.format {
            ImageFormat::Jpeg => image
                .to_rgb8()
                .write_with_encoder(JpegEncoder::new_with_quality(
                    &mut output,
                    Self::JPEG_QUALITY,
                )),
            ImageFormat::WebP => image.to_rgba8().write_to(&mut output, ImageFormat::WebP),
            format => image.write_to(&mut output, format),
        };
        encoded
            .map_err(|error| OrmError::Attachment(format!("cannot encode an image: {error}")))?;
        Ok(output.into_inner())
    }

    fn refusal(term: CodeTerm) -> OrmError {
        CrisolError::Validation(term.source.to_owned()).into()
    }
}

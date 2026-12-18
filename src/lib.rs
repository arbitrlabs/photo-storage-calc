#![no_std]
#![forbid(unsafe_code)]
//! Zero-dependency `#![no_std]` media capacity math for decimal storage tiers
//! (`1 GB = 1,000,000,000` bytes).
//!
//! Reference byte rates match the verified device tables used by the web calculators at
//! [Photo Storage Capacity Calculator](https://storagebites.com/how-many-photos) and
//! [Video Storage Calculator](https://storagebites.com/video-storage-calculator):
//!
//! - **iPhone 24 MP default HEIF:** ~`3_000_000` bytes (`3 MB`)
//! - **iPhone 48 MP HEIF Max:** ~`5_000_000` bytes (`5 MB`)
//! - **Canon EOS R50 24 MP JPEG:** ~`8_700_000` bytes (`8.7 MB`)
//! - **Canon EOS R50 24 MP RAW:** ~`27_000_000` bytes (`27 MB`)
//! - **Apple ProRAW 48 MP:** ~`75_000_000` bytes (`75 MB`)
//! - **iPhone Video:** `60 MB/min` (1080p30), `170 MB/min` (4K30), `400 MB/min` (4K60)

/// One decimal gigabyte as sold on drives, memory cards, and cloud plans.
pub const BYTES_PER_DECIMAL_GB: u64 = 1_000_000_000;

/// Verified camera photo presets in bytes per image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhotoFormat {
    /// Default 24 MP iPhone HEIF (~3 MB).
    IphoneHeif24Mp,
    /// 48 MP iPhone HEIF Max (~5 MB).
    IphoneHeif48Mp,
    /// 24 MP mirrorless camera JPEG (~8.7 MB, Canon EOS R50 manual).
    CameraJpeg24Mp,
    /// 24 MP mirrorless camera RAW (~27 MB, Canon EOS R50 manual).
    CameraRaw24Mp,
    /// 48 MP Apple ProRAW (~75 MB, Apple Support 119916).
    AppleProRaw48Mp,
}

impl PhotoFormat {
    /// Typical file size in decimal bytes.
    #[must_use]
    pub const fn bytes_per_photo(self) -> u64 {
        match self {
            Self::IphoneHeif24Mp => 3_000_000,
            Self::IphoneHeif48Mp => 5_000_000,
            Self::CameraJpeg24Mp => 8_700_000,
            Self::CameraRaw24Mp => 27_000_000,
            Self::AppleProRaw48Mp => 75_000_000,
        }
    }
}

/// Verified iPhone video recording presets in bytes per minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoFormat {
    /// 1080p at 30 fps (~60 MB/min).
    Hd1080p30,
    /// 4K at 30 fps (~170 MB/min).
    Uhd4k30,
    /// 4K at 60 fps (~400 MB/min).
    Uhd4k60,
}

impl VideoFormat {
    /// Typical byte rate per minute of recorded video.
    #[must_use]
    pub const fn bytes_per_minute(self) -> u64 {
        match self {
            Self::Hd1080p30 => 60_000_000,
            Self::Uhd4k30 => 170_000_000,
            Self::Uhd4k60 => 400_000_000,
        }
    }
}

/// Whole photos of `bytes_per_photo` that fit in `storage_gb` decimal gigabytes.
#[must_use]
pub const fn photos_in_gb(storage_gb: u64, bytes_per_photo: u64) -> u64 {
    if bytes_per_photo == 0 {
        return 0;
    }
    storage_gb.saturating_mul(BYTES_PER_DECIMAL_GB) / bytes_per_photo
}

/// Tenths of an hour of video (`277` = `27.7` hours) that fit in `storage_gb` decimal gigabytes,
/// floored to one decimal place to match the web calculator.
#[must_use]
pub const fn video_tenths_hours_in_gb(storage_gb: u64, bytes_per_minute: u64) -> u64 {
    if bytes_per_minute == 0 {
        return 0;
    }
    let total_bytes = storage_gb.saturating_mul(BYTES_PER_DECIMAL_GB);
    total_bytes.saturating_mul(10) / (bytes_per_minute.saturating_mul(60))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_verified_100gb_tables() {
        assert_eq!(photos_in_gb(100, PhotoFormat::IphoneHeif24Mp.bytes_per_photo()), 33_333);
        assert_eq!(photos_in_gb(100, PhotoFormat::IphoneHeif48Mp.bytes_per_photo()), 20_000);
        assert_eq!(photos_in_gb(100, PhotoFormat::CameraJpeg24Mp.bytes_per_photo()), 11_494);
        assert_eq!(photos_in_gb(100, PhotoFormat::CameraRaw24Mp.bytes_per_photo()), 3_703);
        assert_eq!(photos_in_gb(100, PhotoFormat::AppleProRaw48Mp.bytes_per_photo()), 1_333);
        assert_eq!(video_tenths_hours_in_gb(100, VideoFormat::Hd1080p30.bytes_per_minute()), 277);
        assert_eq!(video_tenths_hours_in_gb(100, VideoFormat::Uhd4k30.bytes_per_minute()), 98);
        assert_eq!(video_tenths_hours_in_gb(100, VideoFormat::Uhd4k60.bytes_per_minute()), 41);
    }
}

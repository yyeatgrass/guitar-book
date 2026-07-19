use crate::models::ImageSearchHit;
use futures::future::join_all;
use image::imageops::FilterType;
use reqwest::Client;
use std::time::Duration;

const ANALYZE_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_KEEP: usize = 10;
/// Minimum staff-likeness score to keep a preview.
const MIN_SHEET_SCORE: f32 = 2.4;

/// Drop obvious cover/title graphics, then keep thumbnails that look like notation.
pub async fn filter_sheet_like_images(
    client: &Client,
    hits: Vec<ImageSearchHit>,
    referer: &str,
) -> Vec<ImageSearchHit> {
    let candidates: Vec<ImageSearchHit> = hits
        .into_iter()
        .filter(|hit| !is_likely_cover_metadata(hit))
        .collect();
    if candidates.is_empty() {
        return Vec::new();
    }

    let mut scored = Vec::new();
    for chunk in candidates.chunks(6) {
        let tasks = chunk.iter().map(|hit| {
            let client = client.clone();
            let referer = referer.to_string();
            let hit = hit.clone();
            async move {
                let score = score_thumbnail(&client, &hit.thumbnail_url, &referer).await;
                (hit, score)
            }
        });
        scored.extend(join_all(tasks).await);
        let kept_so_far = scored
            .iter()
            .filter(|(_, score)| *score >= MIN_SHEET_SCORE)
            .count();
        if kept_so_far >= MAX_KEEP {
            break;
        }
    }

    let mut kept: Vec<(ImageSearchHit, f32)> = scored
        .into_iter()
        .filter(|(_, score)| *score >= MIN_SHEET_SCORE)
        .collect();
    kept.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    kept.into_iter()
        .take(MAX_KEEP)
        .map(|(hit, _)| hit)
        .collect()
}

pub fn is_likely_cover_metadata(hit: &ImageSearchHit) -> bool {
    let title = hit.title.to_lowercase();
    let blob = format!(
        "{} {} {}",
        hit.title.to_lowercase(),
        hit.page_url.to_lowercase(),
        hit.image_url.to_lowercase()
    );

    const REJECT_PHRASES: &[&str] = &[
        "封面",
        "海报",
        "宣传",
        "壁纸",
        "头像",
        "直播",
        "减法音乐",
        "mv封面",
        "专辑封面",
        "cover art",
        "album cover",
        "wallpaper",
        "thumbnail_avatar",
    ];
    if REJECT_PHRASES.iter().any(|phrase| blob.contains(phrase)) {
        return true;
    }

    // Social title cards: many hashtags + Douyin/TikTok wording, little notation detail.
    let hashtags = hit.title.chars().filter(|ch| *ch == '#').count();
    if hashtags >= 2
        && (title.contains("抖音")
            || title.contains("douyin")
            || title.contains("tiktok")
            || hit.page_url.contains("douyin.com"))
        && !title.contains("简谱")
        && !title.contains("六线")
        && !title.contains("五线")
        && !title.contains("chord")
        && !title.contains("tab")
    {
        return true;
    }

    false
}

async fn score_thumbnail(client: &Client, url: &str, referer: &str) -> f32 {
    let request = client
        .get(url)
        .header(reqwest::header::REFERER, referer)
        .header(
            reqwest::header::ACCEPT,
            "image/avif,image/webp,image/*,*/*;q=0.8",
        )
        .timeout(ANALYZE_TIMEOUT);
    let Ok(response) = request.send().await else {
        return 0.0;
    };
    if !response.status().is_success() {
        return 0.0;
    }
    let Ok(bytes) = response.bytes().await else {
        return 0.0;
    };
    sheet_music_score(&bytes).unwrap_or(0.0)
}

/// Score how much an image resembles sheet/tab notation (staff-like horizontal structure).
pub fn sheet_music_score(bytes: &[u8]) -> Option<f32> {
    let img = image::load_from_memory(bytes).ok()?.to_luma8();
    let (width, height) = img.dimensions();
    if width < 24 || height < 24 {
        return Some(0.0);
    }

    let target_w = 120u32;
    let target_h = ((height as f32) * (target_w as f32) / (width as f32))
        .round()
        .clamp(48.0, 180.0) as u32;
    let img = image::imageops::resize(&img, target_w, target_h, FilterType::Triangle);
    let (width, height) = img.dimensions();

    let mut row_edge = Vec::with_capacity(height as usize);
    let mut dark_rows = 0usize;
    let mut total_lum = 0f32;

    for y in 0..height {
        let mut edge = 0f32;
        let mut dark = 0u32;
        let mut lum = 0f32;
        for x in 0..width {
            let p = img.get_pixel(x, y)[0] as f32;
            lum += p;
            if p < 145.0 {
                dark += 1;
            }
            if y + 1 < height {
                let below = img.get_pixel(x, y + 1)[0] as f32;
                edge += (p - below).abs();
            }
        }
        let darkness = dark as f32 / width as f32;
        if (0.12..=0.78).contains(&darkness) {
            dark_rows += 1;
        }
        row_edge.push(edge / width as f32);
        total_lum += lum / width as f32;
    }

    let mean_edge = row_edge.iter().sum::<f32>() / row_edge.len().max(1) as f32;
    let mut peaks = 0usize;
    for y in 1..row_edge.len().saturating_sub(1) {
        if row_edge[y] > row_edge[y - 1]
            && row_edge[y] >= row_edge[y + 1]
            && row_edge[y] > mean_edge * 1.25
            && row_edge[y] > 8.0
        {
            peaks += 1;
        }
    }

    let strong_edge_rows = row_edge
        .iter()
        .filter(|&&edge| edge > mean_edge * 1.35 && edge > 7.0)
        .count();
    let edge_ratio = strong_edge_rows as f32 / height.max(1) as f32;
    let dark_ratio = dark_rows as f32 / height.max(1) as f32;
    let mean_lum = total_lum / height.max(1) as f32;

    // Sheet/tab pages: many horizontal edge peaks, moderate ink coverage.
    // Title cards: bright background, few staff-like bands, sparse edge peaks.
    let mut score = peaks as f32 * 0.22 + edge_ratio * 8.5 + dark_ratio * 2.0;
    if mean_lum > 210.0 && peaks < 8 {
        score *= 0.45;
    }
    if peaks >= 12 && edge_ratio >= 0.12 {
        score += 1.2;
    }
    Some(score)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Luma};

    fn png_bytes(img: ImageBuffer<Luma<u8>, Vec<u8>>) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut bytes);
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut cursor, image::ImageFormat::Png)
            .unwrap();
        bytes
    }

    #[test]
    fn scores_staff_lines_higher_than_blank_cover() {
        let mut staff = ImageBuffer::from_pixel(200, 280, Luma([245u8]));
        for line_y in [
            40, 48, 56, 64, 72, 110, 118, 126, 134, 142, 180, 188, 196, 204, 212,
        ] {
            for x in 10..190 {
                staff.put_pixel(x, line_y, Luma([30u8]));
                // light note-like marks
                if x % 17 == 0 {
                    staff.put_pixel(x, line_y.saturating_sub(3), Luma([20u8]));
                }
            }
        }

        let mut cover = ImageBuffer::from_pixel(200, 280, Luma([250u8]));
        // Big solid title block — few thin horizontal staff lines.
        for y in 90..140 {
            for x in 30..170 {
                cover.put_pixel(x, y, Luma([40u8]));
            }
        }

        let staff_score = sheet_music_score(&png_bytes(staff)).unwrap();
        let cover_score = sheet_music_score(&png_bytes(cover)).unwrap();
        assert!(
            staff_score > cover_score,
            "staff={staff_score} cover={cover_score}"
        );
        assert!(
            staff_score >= MIN_SHEET_SCORE,
            "staff score too low: {staff_score}"
        );
        assert!(
            cover_score < MIN_SHEET_SCORE,
            "cover score too high: {cover_score}"
        );
    }

    #[test]
    fn rejects_douyin_hashtag_title_cards() {
        let hit = ImageSearchHit {
            id: "x".into(),
            title: "下一次爱情来的时候吉他谱 #吉他谱 #吉他 #乐谱 - 抖音".into(),
            provider: "Baidu Images".into(),
            thumbnail_url: "https://img0.baidu.com/a.jpg".into(),
            image_url: "https://img0.baidu.com/a.jpg".into(),
            page_url: "https://www.douyin.com/video/1".into(),
        };
        assert!(is_likely_cover_metadata(&hit));
    }

    #[test]
    fn keeps_normal_sheet_titles() {
        let hit = ImageSearchHit {
            id: "x".into(),
            title: "晴天吉他谱_周杰伦_G调弹唱六线谱".into(),
            provider: "Baidu Images".into(),
            thumbnail_url: "https://img0.baidu.com/a.jpg".into(),
            image_url: "https://img0.baidu.com/a.jpg".into(),
            page_url: "https://www.jianpujia.com/jitapu/1.html".into(),
        };
        assert!(!is_likely_cover_metadata(&hit));
    }
}

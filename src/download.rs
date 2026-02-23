use std::io::Write;
use std::path::{Path, PathBuf};

/// DB-IP Lite 파일 종류
#[derive(Clone, Copy)]
pub enum DbKind {
    Asn,
    Country,
}

impl DbKind {
    fn prefix(self) -> &'static str {
        match self {
            DbKind::Asn => "dbip-asn-lite",
            DbKind::Country => "dbip-country-lite",
        }
    }
}

/// data/ 디렉터리에서 prefix로 시작하는 CSV를 찾아 반환
pub fn find_csv(dir: &Path, kind: DbKind) -> Option<PathBuf> {
    let prefix = kind.prefix();
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(prefix) && name.ends_with(".csv") {
            Some(e.path())
        } else {
            None
        }
    })
}

/// 현재 연월 기준 DB-IP 다운로드 URL 생성
fn download_url(kind: DbKind, year: i32, month: u32) -> String {
    format!(
        "https://download.db-ip.com/free/{}-{:04}-{:02}.csv.gz",
        kind.prefix(),
        year,
        month
    )
}

/// 현재 연월을 반환 (UTC 기준)
fn current_ym() -> (i32, u32) {
    // std만으로 UTC 시각을 가져오기 위해 UNIX timestamp를 직접 계산
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    unix_to_ym(secs)
}

fn unix_to_ym(secs: u64) -> (i32, u32) {
    // 그레고리력 날짜 계산 (시간대 고려 없이 UTC)
    let days = (secs / 86400) as i64;
    // Civil day from epoch: 1970-01-01
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    (year as i32, month as u32)
}

/// gz 스트림을 다운로드하여 압축 해제 후 dest 경로에 저장
async fn download_and_decompress(url: &str, dest: &Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("  Downloading {url} ...");

    let response = reqwest::get(url).await?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}: {url}", response.status()).into());
    }

    let gz_bytes = response.bytes().await?;
    println!("  Decompressing ...");

    let mut decoder = flate2::read::GzDecoder::new(gz_bytes.as_ref());
    let mut file = std::fs::File::create(dest)?;
    std::io::copy(&mut decoder, &mut file)?;
    file.flush()?;

    println!("  Saved to {:?}", dest);
    Ok(())
}

/// 필요하면 다운로드하여 CSV 경로를 반환.
/// - 이미 최신 월 파일이 있으면 그냥 반환
/// - 없으면 다운로드 (현재 월 실패 시 전월로 재시도)
pub async fn ensure_csv(data_dir: &Path, kind: DbKind) -> Result<PathBuf, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(data_dir)?;

    if let Some(existing) = find_csv(data_dir, kind) {
        let (year, month) = current_ym();
        let expected_name = format!("{}-{:04}-{:02}.csv", kind.prefix(), year, month);
        if existing.file_name().map(|n| n.to_string_lossy().as_ref() == expected_name).unwrap_or(false) {
            println!("  {:?} is up to date.", existing.file_name().unwrap());
            return Ok(existing);
        }
        // 오래된 파일 삭제
        println!("  Removing outdated {:?}", existing.file_name().unwrap());
        let _ = std::fs::remove_file(&existing);
    }

    let (year, month) = current_ym();
    let dest_name = format!("{}-{:04}-{:02}.csv", kind.prefix(), year, month);
    let dest = data_dir.join(&dest_name);

    // 현재 월 시도
    let url = download_url(kind, year, month);
    match download_and_decompress(&url, &dest).await {
        Ok(()) => return Ok(dest),
        Err(e) => {
            println!("  Current month download failed ({e}), trying previous month...");
            let _ = std::fs::remove_file(&dest);
        }
    }

    // 전월 시도
    let (prev_year, prev_month) = if month == 1 { (year - 1, 12) } else { (year, month - 1) };
    let prev_dest_name = format!("{}-{:04}-{:02}.csv", kind.prefix(), prev_year, prev_month);
    let prev_dest = data_dir.join(&prev_dest_name);
    let prev_url = download_url(kind, prev_year, prev_month);

    download_and_decompress(&prev_url, &prev_dest).await?;
    Ok(prev_dest)
}

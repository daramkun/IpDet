# CLAUDE.md

이 파일은 이 저장소 내 코드와 함께 Claude Code(claude.ai/code)에 가이드를 제공하는 용도로 사용합니다.

## 프로젝트

`IpDet`는 접속한 사용자의 IP 정보를 보여주는 웹사이트 프로젝트입니다. 접속한 사용자의 IP(v4, v6), 해당 IP 대역의 ASN 정보 및 국가 정보를 표시해줍니다.

DB-IP 서비스에서 제공하는 Lite CSV 파일을 활용합니다.

Apache, nginx 등에서 리버스 프록시를 사용하는 경우를 위해 Socket의 Remote Address를 fallback으로 하여 X-Forwarded-For 및 X-Real-IP 헤더 정보를 활용합니다.

### 엔드포인트
| 경로 | 목적 |
| --- | --- |
| `/` | IP 정보를 표시하는 메인 페이지 |
| `/api/ip` | IP 정보를 JSON 형식으로 반환하는 API 엔드포인트 |

## 데이터 파일 준비

`data/` 디렉터리(`.gitignore`에 포함)에 DB-IP Lite CSV 파일을 배치해야 합니다.

- `data/dbip-asn-lite-YYYY-MM.csv` — ASN 데이터
- `data/dbip-country-lite-YYYY-MM.csv` — 국가 데이터

파일명은 `dbip-asn-lite`와 `dbip-country-lite`로 시작하기만 하면 됩니다. 날짜 부분은 자동 탐색됩니다.

CSV 포맷(헤더 없음):
- ASN: `ip_start, ip_end, asn, organization`
- Country: `ip_start, ip_end, country_code`

환경변수 `DATA_DIR`로 데이터 디렉터리 경로를 변경할 수 있습니다.

## 명령 목록

```bash
# Build
cargo build

# Build release
cargo build --release

# Run (data/ 디렉터리에 CSV 파일 필요)
cargo run

# 포트 및 데이터 디렉터리 지정
PORT=8080 DATA_DIR=/path/to/data cargo run

# Test
cargo test

# Run a single test
cargo test <test_name>

# Lint
cargo clippy

# Format
cargo fmt

# Check (faster than build, no output binary)
cargo check
```

## 아키텍처

```
src/
├── main.rs      — AppState, 라우터, 서버 바인딩
├── db.rs        — AsnDb / CountryDb: CSV 로드 → 정렬된 Vec, partition_point() Binary Search
└── handler.rs   — IP 추출(헤더 우선), DB 조회, JSON/HTML 응답

templates/
└── index.html   — Askama 컴파일 타임 HTML 템플릿
```

### IP 조회 방식

앱 시작 시 CSV를 전체 메모리에 로드하여 `start` 기준으로 정렬합니다. 요청마다 `partition_point()`를 이용한 O(log N) Binary Search로 범위를 조회합니다. IPv4와 IPv6는 모두 `u128`로 통일하여 단일 Vec에서 처리합니다.

### 기술 스택
- 웹 프레임워크: **axum 0.8** + **tokio**
- CSV 파싱: **csv** + **serde**
- HTML 템플릿: **askama** (컴파일 타임)
- JSON: **serde_json**

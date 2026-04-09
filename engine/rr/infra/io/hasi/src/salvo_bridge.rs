//! Salvo bridge for HASI (std-only, behind `salvo-bridge` feature).
//! Provides a thin adapter to fetch artifacts by HURI.

use salvo::prelude::*;

use crate::http_bridge;

/// Minimal HURI wrapper extracted from request path.
pub struct HuriPath(pub String);

#[inline]
fn extract_huri(req: &Request) -> Result<HuriPath, StatusCode> {
    let path = req.uri().path();
    let huri = http_bridge::normalize_huri(path).map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(HuriPath(huri))
}

/// Handler: fetch artifact bytes via HASI.
#[handler]
pub async fn hasi_get(req: &mut Request, res: &mut Response) {
    let HuriPath(huri) = match extract_huri(req) {
        Ok(path) => path,
        Err(code) => {
            res.stuff(code, "invalid HURI path");
            return;
        }
    };

    // Realm/aid can come from auth headers later.
    let realm = "public";
    match http_bridge::read_filtered_artifact(&huri, realm) {
        Ok(filtered) => {
            let _ = res.add_header("content-type", "application/octet-stream", true);
            res.status_code(StatusCode::OK);
            let _ = res.write_body(filtered);
        }
        Err(err) => {
            res.stuff(StatusCode::NOT_FOUND, format!("HASI read error: {err}"));
        }
    }
}

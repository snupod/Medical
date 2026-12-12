use laravel::http::Request;

use crate::kernel::bahasa::Bahasa;

/// Bahasa pilihan dari cookie `bahasa` pada permintaan ini.
pub fn dari_request(request: &Request) -> Bahasa {
    Bahasa::dari(request.cookie("bahasa").as_deref())
}

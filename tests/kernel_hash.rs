use laravel::hash;

/// Hash bcrypt buatan PHP 8.5 (`password_hash`, awalan `$2y$`) untuk sandi uji.
const HASH_PHP_Y2: &str = "$2y$12$mdk5WdLyJ3jCX5iAnZLgFep.qBEdTUikofm7wPRIzwDGFu5/MRq4S";
const SANDI: &str = "rahasia-uji";

#[laravel::test]
async fn sukses_auth_verifikasi_sandi_dari_hash_php_y2() {
    assert!(hash::check(SANDI, HASH_PHP_Y2).await);
}

#[laravel::test]
async fn gagal_auth_verifikasi_sandi_dari_hash_php_y2_sandi_salah() {
    assert!(!hash::check("salah", HASH_PHP_Y2).await);
}

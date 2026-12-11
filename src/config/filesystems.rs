//! Disk penyimpanan aplikasi. Disk `setting` meng-serve logo profil di `/setting/*`, path yang
//! sama seperti aplikasi lama.

use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk(
        "setting",
        LocalDisk::new("storage/app/setting").mount("/setting").public(),
    );

    // Foto pasien tidak disajikan langsung: data pribadi, dan halaman lama tidak menampilkannya
    // dari server (lama: disk publik di `/storage/pasien/*`).
    filesystems.add_disk("pasien", LocalDisk::new("storage/app/pasien"));

    filesystems
}

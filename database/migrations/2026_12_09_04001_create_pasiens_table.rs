use laravel::db::Transaction;

/// Kolom teks opsional: data BPJS/Satu Sehat, alamat, kontak, penjamin, dan foto.
const TEKS_OPSIONAL: [&str; 15] = [
    "kode_ihs",
    "no_bpjs",
    "tgl_exp_bpjs",
    "kelas_bpjs",
    "jenis_peserta_bpjs",
    "provide",
    "kodeprovide",
    "hubungan_keluarga",
    "alamat",
    "telepon",
    "penjamin_2_no",
    "penjamin_3_no",
    "foto",
    "pst_prol",
    "pst_prb",
];

/// Kode alamat. Lama bilangan bulat (`rt`, `rw`, `kode_pos`), sehingga angka nol di depan (mis.
/// RT 003) hilang; kini teks (lihat `PERUBAHAN`).
const KODE_ALAMAT: [&str; 7] = ["rt", "rw", "kode_pos", "provinsi_kode", "kabupaten_kode", "kecamatan_kode", "desa_kode"];

/// Kolom yang berisi id data induk dan tabel yang dirujuknya. Aplikasi lama menyimpan id sebagai
/// teks atau bilangan tanpa kunci asing; kini kunci asing bernama jelas (lihat `PERUBAHAN`).
const KUNCI_ASING: [(&str, &str); 11] = [
    ("kelamin_id", "kelamins"),
    ("goldar_id", "goldars"),
    ("agama_id", "agamas"),
    ("pernikahan_id", "pernikahans"),
    ("pendidikan_id", "pendidikans"),
    ("pekerjaan_id", "pekerjaans"),
    ("suku_id", "sukus"),
    ("bahasa_id", "bahasas"),
    ("bangsa_id", "bangsas"),
    ("penjamin_2_asuransi_id", "asuransis"),
    ("penjamin_3_asuransi_id", "asuransis"),
];

/// Kolom yang dipakai mencari dan menyaring daftar pasien.
const INDEKS: [&str; 5] = ["nik", "no_bpjs", "jenis_kelamin", "verifikasi", "created_at"];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pasiens", |table| {
            table.id();
            // Nama pengguna yang terakhir menyimpan baris ini (stempel audit).
            table.string("user_input").nullable();
            table.string("uuid").length(36);
            table.string("no_rm").unique();
            table.string("nik").nullable();
            table.string("nama");
            table.string("tempat_lahir").nullable();
            // Lama menyimpannya sebagai teks; kini tanggal (lihat `PERUBAHAN`).
            table.date("tanggal_lahir").nullable();
            table.enumeration("jenis_kelamin", ["L", "P"]).nullable();
            table.string("kewarganegaraan");
            // 1 berarti data belum lengkap, 2 berarti sudah terverifikasi (lihat `domain::Verifikasi`).
            table.integer("verifikasi").nullable();
            // Lama teks bernilai "1" atau kosong; kini benar/salah (lihat `PERUBAHAN`).
            table.boolean("gen_const").default(false);
            table.timestamps();

            for kolom in TEKS_OPSIONAL {
                table.string(kolom).nullable();
            }
            for kolom in KODE_ALAMAT {
                table.string(kolom).nullable();
            }
            for (kolom, tabel) in KUNCI_ASING {
                table
                    .foreign_id(kolom)
                    .nullable()
                    .references(tabel)
                    .null_on_delete();
            }
            for kolom in INDEKS {
                table.index(kolom);
            }
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pendaftarans", |table| {
            table.id();
            // Kolom `tanggal_kujungan` dipertahankan persis (termasuk ejaannya) demi paritas
            // cutover; isinya teks `YYYY-MM-DD HH:MM:SS` yang diurai SQL saat menyaring per hari.
            table.string("tanggal_kujungan");
            table.string("nomor_rm");
            table.foreign_id("pasien_id").nullable().references("pasiens").null_on_delete();
            table.string("nomor_register");
            table.foreign_id("poli_id").nullable().references("polis").null_on_delete();
            table.foreign_id("dokter_id").nullable().references("dokters").null_on_delete();
            // Nama kolom asli kapital; isinya id penjamin.
            table.foreign_id("Penjamin").nullable().references("penjamins").null_on_delete();
            table.string("antrian").nullable();
            table.string("no_urut").nullable();
            table.text("alasan_batal").nullable();
            // 1=offline, 2=online, 3=BPJS/MJKN (teks, seperti lama).
            table.string("status").nullable();
            table.decimal("biaya_registrasi", 14, 2).nullable();
            table.string("jenis_kunjungan").nullable();
            table.string("perawatan").nullable();
            table.timestamp("tanggal_pulang").nullable();
            table.boolean("final_hasil").default(false);
            table.integer("final_hasil_oleh").nullable();
            table.timestamp("final_hasil_tanggal").nullable();
            table.timestamps();

            // Papan kunjungan dan nomor register selalu dibaca per hari/nomor.
            table.index("tanggal_kujungan");
            table.index("nomor_register");
            table.index("final_hasil");
        })
        .await
}

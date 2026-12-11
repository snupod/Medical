use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("perawats", |table| {
            table.id();
            table.string("nama");
            table.string("profile").nullable();
            table.string("nik");
            table.string("npwp");
            table.date("tgl_masuk");
            // Aplikasi lama memakai integer tanpa kunci asing; posker yang masih dipakai tidak boleh dihapus.
            table.foreign_id("status_pegawaian").nullable().references("poskers").restrict_on_delete();
            table.string("tempat_lahir").nullable();
            table.date("tanggal_lahir").nullable();
            table.string("alamat").nullable();
            table.integer("rt").nullable();
            table.integer("rw").nullable();
            table.integer("kode_pos").nullable();
            table.string("kewarganegaraan");
            table.string("seks").nullable();
            table.string("agama").nullable();
            table.string("pendidikan").nullable();
            table.big_integer("goldar").unsigned().nullable();
            table.string("pernikahan").nullable();
            table.string("telepon").nullable();
            table.string("provinsi_kode").nullable();
            table.string("kabupaten_kode").nullable();
            table.string("kecamatan_kode").nullable();
            table.string("desa_kode").nullable();
            table.integer("suku").nullable();
            table.integer("bahasa").nullable();
            table.integer("bangsa").nullable();
            table.integer("verifikasi").nullable();
            // Aplikasi lama menamai kolom ini `users`, padahal isinya id pengguna.
            table.big_integer("user_id").unsigned().nullable().index();
            table.timestamps();
        })
        .await
}

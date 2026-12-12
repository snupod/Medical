import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { SharedProps } from '../../../../../types';

interface Props {
    daftarBarang: BarisMaster[];
    satuanBarangs: [number, string | null][];
    kategoriBarangs: [number, string][];
}

export default function DaftarBarang({ daftarBarang, satuanBarangs, kategoriBarangs }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Daftar Barang"
            judulEn="Item List"
            endpoint="/datamaster/gudang/daftar-barang"
            mode="daftar"
            baris={daftarBarang}
            kolom={[
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'kode', label: 'Kode', labelEn: 'Code', wajib: false },
                { key: 'jenis_barang', label: 'Jenis Barang', labelEn: 'Item Type' },
                { key: 'jenis_inventaris', label: 'Jenis Inventaris', labelEn: 'Inventory Type', wajib: false },
                { key: 'jenis_obat', label: 'Jenis Obat', labelEn: 'Medicine Type', wajib: false },
                { key: 'jenis_generik', label: 'Jenis Generik', labelEn: 'Generic Type', wajib: false },
                { key: 'jenis_formularium', label: 'Jenis Formularium', labelEn: 'Formulary Type', wajib: false },
                { key: 'bentuk_obat', label: 'Bentuk Obat', labelEn: 'Drug Form', wajib: false },
                { key: 'nama_dagang', label: 'Nama Dagang', labelEn: 'Brand Name', wajib: false },
                { key: 'merek', label: 'Merek', labelEn: 'Brand', wajib: false },
                { key: 'nama_industri', label: 'Nama Industri', labelEn: 'Industry Name', wajib: false },
                { key: 'kfa_kode', label: 'Kode KFA', labelEn: 'KFA Code', wajib: false },
                { key: 'deskripsi', label: 'Deskripsi', labelEn: 'Description', wajib: false },
                {
                    key: 'satuan',
                    label: 'Satuan',
                    labelEn: 'Unit',
                    tipe: 'pilihan',
                    wajib: false,
                    opsi: satuanBarangs.map((v) => ({ value: String(v[1] ?? ''), label: String(v[1] ?? '') })),
                },
                { key: 'satuan_kecil', label: 'Satuan Kecil', labelEn: 'Small Unit', wajib: false },
                {
                    key: 'nilai_satuan_kecil',
                    label: 'Nilai Satuan Kecil',
                    labelEn: 'Small Unit Value',
                    tipe: 'angka',
                    wajib: false,
                },
                { key: 'satuan_sedang', label: 'Satuan Sedang', labelEn: 'Medium Unit', wajib: false },
                {
                    key: 'nilai_satuan_sedang',
                    label: 'Nilai Satuan Sedang',
                    labelEn: 'Medium Unit Value',
                    tipe: 'angka',
                    wajib: false,
                },
                { key: 'satuan_besar', label: 'Satuan Besar', labelEn: 'Large Unit', wajib: false },
                {
                    key: 'nilai_satuan_besar',
                    label: 'Nilai Satuan Besar',
                    labelEn: 'Large Unit Value',
                    tipe: 'angka',
                    wajib: false,
                },
                { key: 'penyimpanan', label: 'Penyimpanan', labelEn: 'Storage', wajib: false },
                { key: 'barcode', label: 'Barcode', labelEn: 'Barcode', wajib: false },
                {
                    key: 'gudang_kategori',
                    label: 'Kategori Gudang',
                    labelEn: 'Warehouse Category',
                    tipe: 'pilihan',
                    wajib: false,
                    opsi: kategoriBarangs.map((v) => ({ value: String(v[0]), label: String(v[1] ?? '') })),
                },
                { key: 'bhp', label: 'BHP', labelEn: 'BHP', wajib: false },
                { key: 'stok_minimal', label: 'Stok Minimal', labelEn: 'Minimum Stock', tipe: 'angka', wajib: false },
            ]}
            kolomTampil={[
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'jenis_barang', label: 'Jenis Barang', labelEn: 'Item Type' },
                { key: 'nama_dagang', label: 'Nama Dagang', labelEn: 'Brand Name' },
                { key: 'barcode', label: 'Barcode', labelEn: 'Barcode' },
                { key: 'stok_minimal', label: 'Stok Minimal', labelEn: 'Minimum Stock', tipe: 'angka' },
            ]}
        />
    );
}

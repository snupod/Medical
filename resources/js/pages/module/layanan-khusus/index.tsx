import { usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import CrudLayanan, { teksBaris, type BarisLayanan } from '../../../components/CrudLayanan';
import type { SharedProps } from '../../../types';

interface Props {
    daftar: BarisLayanan[];
    filters: { q: string };
    ruangans: unknown[];
}

export default function LayananKhusus({ daftar, filters }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <CrudLayanan
            judul="Layanan Khusus"
            judulEn="Special Services"
            endpoint="/layanan-khusus"
            izinKelola="layanan_khusus.kelola"
            daftar={daftar}
            filters={filters}
            labelBaris={(b) => `${teksBaris(b.jenis)} — ${teksBaris(b.nama_ruang)}`}
            fields={[
                {
                    kunci: 'jenis',
                    label: s.jenis,
                    tipe: 'select',
                    wajib: true,
                    opsi: ['ICU', 'HCU', 'NICU', 'HD'].map((v) => ({ nilai: v, label: v })),
                },
                { kunci: 'nama_ruang', label: s.namaRuang, tipe: 'teks', wajib: true, maks: 100 },
                { kunci: 'kapasitas', label: 'Kapasitas', labelEn: 'Capacity', tipe: 'angka' },
                { kunci: 'terisi', label: 'Terisi', labelEn: 'Occupied', tipe: 'angka' },
                { kunci: 'aktif', label: s.aktif, tipe: 'checkbox', awal: true },
            ]}
            kolom={[
                { kunci: 'jenis', label: s.jenis },
                { kunci: 'nama_ruang', label: s.namaRuang },
                { kunci: 'kapasitas', label: 'Kapasitas', labelEn: 'Capacity' },
                { kunci: 'terisi', label: 'Terisi', labelEn: 'Occupied' },
                {
                    kunci: 'aktif',
                    label: s.status,
                    format: (b) => (b.aktif === true ? s.aktif : s.nonaktif),
                },
            ]}
        />
    );
}

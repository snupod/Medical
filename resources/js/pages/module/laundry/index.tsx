import { usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import CrudLayanan, { teksBaris, type BarisLayanan } from '../../../components/CrudLayanan';
import type { SharedProps } from '../../../types';

interface Props {
    daftar: BarisLayanan[];
    filters: { q: string };
}

export default function Laundry({ daftar, filters }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <CrudLayanan
            judul="Catatan Laundry"
            judulEn="Laundry Records"
            endpoint="/laundry"
            izinKelola="laundry.kelola"
            daftar={daftar}
            filters={filters}
            labelBaris={(b) => `${teksBaris(b.jenis_linen)} (${teksBaris(b.tanggal).slice(0, 10)})`}
            fields={[
                {
                    kunci: 'jenis_linen',
                    label: 'Jenis Linen',
                    labelEn: 'Linen Type',
                    tipe: 'teks',
                    wajib: true,
                    maks: 80,
                },
                { kunci: 'qty_kotor', label: 'Qty Kotor', labelEn: 'Dirty Qty', tipe: 'angka', min: 0 },
                { kunci: 'qty_bersih', label: 'Qty Bersih', labelEn: 'Clean Qty', tipe: 'angka', min: 0 },
                {
                    kunci: 'tanggal',
                    label: s.tanggal,
                    tipe: 'tanggal',
                    wajib: true,
                    awal: () => new Date().toISOString().slice(0, 10),
                },
                { kunci: 'catatan', label: s.catatan, tipe: 'textarea' },
            ]}
            kolom={[
                {
                    kunci: 'tanggal',
                    label: s.tanggal,
                    format: (b) => teksBaris(b.tanggal).slice(0, 10),
                },
                { kunci: 'jenis_linen', label: 'Jenis Linen', labelEn: 'Linen Type' },
                { kunci: 'qty_kotor', label: 'Qty Kotor', labelEn: 'Dirty Qty' },
                { kunci: 'qty_bersih', label: 'Qty Bersih', labelEn: 'Clean Qty' },
                { kunci: 'catatan', label: s.catatan },
            ]}
        />
    );
}

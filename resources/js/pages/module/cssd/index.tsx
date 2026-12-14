import { usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import CrudLayanan, { teksBaris, type BarisLayanan } from '../../../components/CrudLayanan';
import type { SharedProps } from '../../../types';

interface Props {
    daftar: BarisLayanan[];
    filters: { q: string };
}

const STATUS_CSSD = ['kotor', 'cuci', 'steril', 'distribusi', 'rusak'];

export default function Cssd({ daftar, filters }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <CrudLayanan
            judul="Paket CSSD"
            judulEn="CSSD Packages"
            endpoint="/cssd"
            izinKelola="cssd.kelola"
            daftar={daftar}
            filters={filters}
            labelBaris={(b) => teksBaris(b.nama_paket) || String(b.id)}
            fields={[
                {
                    kunci: 'nama_paket',
                    label: 'Nama Paket',
                    labelEn: 'Package Name',
                    tipe: 'teks',
                    wajib: true,
                    maks: 120,
                },
                { kunci: 'jenis', label: s.jenis, tipe: 'teks', maks: 40 },
                {
                    kunci: 'status',
                    label: s.status,
                    tipe: 'select',
                    awal: 'kotor',
                    opsi: STATUS_CSSD.map((v) => ({ nilai: v, label: v })),
                },
                { kunci: 'tanggal_status', label: 'Tanggal Status', labelEn: 'Status Date', tipe: 'tanggal' },
                { kunci: 'catatan', label: s.catatan, tipe: 'textarea' },
            ]}
            kolom={[
                { kunci: 'nama_paket', label: 'Nama Paket', labelEn: 'Package Name' },
                { kunci: 'jenis', label: s.jenis },
                { kunci: 'status', label: s.status },
                {
                    kunci: 'tanggal_status',
                    label: 'Tanggal Status',
                    labelEn: 'Status Date',
                    format: (b) => teksBaris(b.tanggal_status).slice(0, 10) || '—',
                },
                { kunci: 'catatan', label: s.catatan },
            ]}
        />
    );
}

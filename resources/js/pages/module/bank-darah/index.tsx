import { usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import CrudLayanan, { teksBaris, type BarisLayanan } from '../../../components/CrudLayanan';
import type { SharedProps } from '../../../types';

interface Props {
    daftar: BarisLayanan[];
    filters: { q: string };
}

export default function BankDarah({ daftar, filters }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <CrudLayanan
            judul="Bank Darah"
            judulEn="Blood Bank"
            endpoint="/bank-darah"
            izinKelola="bank_darah.kelola"
            daftar={daftar}
            filters={filters}
            labelBaris={(b) => `${teksBaris(b.golongan)}${teksBaris(b.rhesus)} — ${teksBaris(b.komponen)}`}
            fields={[
                {
                    kunci: 'golongan',
                    label: s.goldar,
                    tipe: 'select',
                    wajib: true,
                    opsi: ['A', 'B', 'AB', 'O'].map((v) => ({ nilai: v, label: v })),
                },
                {
                    kunci: 'rhesus',
                    label: 'Rhesus',
                    tipe: 'select',
                    wajib: true,
                    opsi: [
                        { nilai: '+', label: '+' },
                        { nilai: '-', label: '-' },
                    ],
                },
                { kunci: 'komponen', label: s.komponen, tipe: 'teks', wajib: true, maks: 40 },
                { kunci: 'jumlah_kantong', label: 'Jumlah Kantong', labelEn: 'Blood Bags', tipe: 'angka' },
                { kunci: 'kedaluwarsa', label: s.kadaluarsa, tipe: 'tanggal' },
            ]}
            kolom={[
                {
                    kunci: 'golongan',
                    label: s.goldar,
                    format: (b) => `${teksBaris(b.golongan)}${teksBaris(b.rhesus)}`,
                },
                { kunci: 'komponen', label: s.komponen },
                { kunci: 'jumlah_kantong', label: 'Jumlah Kantong', labelEn: 'Blood Bags' },
                {
                    kunci: 'kedaluwarsa',
                    label: s.kadaluarsa,
                    format: (b) => teksBaris(b.kedaluwarsa).slice(0, 10) || '—',
                },
            ]}
        />
    );
}

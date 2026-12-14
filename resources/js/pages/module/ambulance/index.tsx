import { usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import CrudLayanan, { teksBaris, type BarisLayanan } from '../../../components/CrudLayanan';
import type { SharedProps } from '../../../types';

interface Supir {
    id: number;
    nama: string;
}

interface Props {
    daftar: BarisLayanan[];
    filters: { q: string };
    supirs: Supir[];
}

export default function Ambulance({ daftar, filters, supirs }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <CrudLayanan
            judul="Armada Ambulance"
            judulEn="Ambulance Fleet"
            endpoint="/ambulance"
            izinKelola="ambulance.kelola"
            daftar={daftar}
            filters={filters}
            labelBaris={(b) => teksBaris(b.nopol) || String(b.id)}
            fields={[
                {
                    kunci: 'nopol',
                    label: 'Nomor Polisi',
                    labelEn: 'License Plate',
                    tipe: 'teks',
                    wajib: true,
                    maks: 15,
                },
                {
                    kunci: 'supir_id',
                    label: 'Supir (dari pegawai)',
                    labelEn: 'Driver (from staff)',
                    tipe: 'select',
                    kosongLabel: s.tidakDipilih,
                    opsi: () => supirs.map((sp) => ({ nilai: sp.id, label: sp.nama })),
                },
                { kunci: 'supir', label: 'Supir', labelEn: 'Driver', tipe: 'teks', maks: 120 },
                {
                    kunci: 'status',
                    label: s.status,
                    tipe: 'teks',
                    placeholder: 'siaga',
                },
                {
                    kunci: 'tarif_per_km',
                    label: 'Tarif per KM',
                    labelEn: 'Rate per KM',
                    tipe: 'angka',
                    langkah: 'any',
                },
            ]}
            kolom={[
                { kunci: 'nopol', label: 'Nomor Polisi', labelEn: 'License Plate' },
                { kunci: 'supir', label: 'Supir', labelEn: 'Driver' },
                { kunci: 'status', label: s.status },
                {
                    kunci: 'tarif_per_km',
                    label: 'Tarif per KM',
                    labelEn: 'Rate per KM',
                    format: (b) => {
                        const n = Number(b.tarif_per_km ?? 0);
                        return n > 0 ? `Rp${n.toLocaleString('id-ID')}` : '—';
                    },
                },
            ]}
        />
    );
}

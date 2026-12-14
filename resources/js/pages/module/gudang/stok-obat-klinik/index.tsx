import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { HalamanStokGudang } from '../../../../components/GudangStok';
import type { SharedProps } from '../../../../types';

interface BarisStok {
    kode_obat_alkes: string;
    nama_obat_alkes: string;
    total_stok: number;
}

interface Props {
    stok_obat: BarisStok[];
    all_stok_obat_klinik: unknown[];
}

export default function StokObatKlinik(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <HalamanStokGudang
            judul={s.stokObatKlinik}
            ringkas={props.stok_obat.map((r) => ({
                kode: r.kode_obat_alkes,
                nama: r.nama_obat_alkes,
                total_stok: r.total_stok,
            }))}
            jenis="barang"
            endpoint="/gudang/stok-obat-klinik/penyesuaian"
        />
    );
}

import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { HalamanStokGudang } from '../../../../components/GudangStok';
import type { SharedProps } from '../../../../types';

interface BarisStokInventaris {
    kode: string;
    nama: string;
    total_stok: number;
}

interface Props {
    stok_inventaris: BarisStokInventaris[];
    all_stok_inventaris_klinik: unknown[];
}

export default function StokInventarisKlinik(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <HalamanStokGudang
            judul={s.stokInventarisKlinik}
            ringkas={props.stok_inventaris}
            jenis="inventaris"
            endpoint="/gudang/stok-inventaris-klinik/penyesuaian"
        />
    );
}

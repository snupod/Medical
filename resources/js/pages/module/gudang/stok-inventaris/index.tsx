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
    all_stok_inventaris: unknown[];
}

export default function StokInventaris(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <HalamanStokGudang
            judul={s.stokInventaris}
            ringkas={props.stok_inventaris}
            jenis="inventaris"
            endpoint="/gudang/stok-inventaris/penyesuaian"
        />
    );
}

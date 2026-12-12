import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { SharedProps } from '../../../../../types';

interface Props {
    kategoriBarangs: BarisMaster[];
}

export default function KategoriBarang({ kategoriBarangs }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Kategori Barang"
            judulEn="Item Category"
            endpoint="/datamaster/gudang/kategori-barang"
            mode="daftar"
            baris={kategoriBarangs}
            kolom={[{ key: 'nama', label: 'Nama', labelEn: 'Name' }]}
        />
    );
}

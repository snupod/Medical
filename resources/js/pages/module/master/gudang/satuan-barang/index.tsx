import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { SharedProps } from '../../../../../types';

interface Props {
    satuanBarangs: BarisMaster[];
}

export default function SatuanBarang({ satuanBarangs }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Satuan Barang"
            judulEn="Unit of Measure"
            endpoint="/datamaster/gudang/satuan-barang"
            mode="daftar"
            baris={satuanBarangs}
            kolom={[{ key: 'nama', label: 'Nama', labelEn: 'Name' }]}
        />
    );
}

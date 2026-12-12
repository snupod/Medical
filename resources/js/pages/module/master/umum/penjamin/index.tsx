import { usePage } from '@inertiajs/react';

import DataUmum, { type Baris } from '../../../../../components/DataUmum';
import type { SharedProps } from '../../../../../types';

export default function Penjamin({ penjamins }: { penjamins: Baris[] }) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <DataUmum
            bahasa={bahasa}
            judul="Penjamin"
            judulEn="Guarantor"
            endpoint="/datamaster/umum/penjamin"
            baris={penjamins}
            kolom={[{ key: 'nama', label: 'Nama', labelEn: 'Name' }]}
        />
    );
}

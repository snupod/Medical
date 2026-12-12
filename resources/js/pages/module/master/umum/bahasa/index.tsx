import { usePage } from '@inertiajs/react';

import DataUmum, { type Baris } from '../../../../../components/DataUmum';
import type { SharedProps } from '../../../../../types';

export default function Bahasa({ bahasas }: { bahasas: Baris[] }) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <DataUmum
            bahasa={bahasa}
            judul="Bahasa"
            judulEn="Language"
            endpoint="/datamaster/umum/bahasa"
            baris={bahasas}
            kolom={[{ key: 'nama', label: 'Nama', labelEn: 'Name' }]}
        />
    );
}

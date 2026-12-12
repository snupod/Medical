import { usePage } from '@inertiajs/react';

import DataUmum, { type Baris } from '../../../../../components/DataUmum';
import type { SharedProps } from '../../../../../types';

export default function GolonganDarah({ goldars }: { goldars: Baris[] }) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <DataUmum
            bahasa={bahasa}
            judul="Golongan Darah"
            judulEn="Blood Type"
            endpoint="/datamaster/umum/golongan-darah"
            baris={goldars}
            kolom={[
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'rhesus', label: 'Rhesus', labelEn: 'Rhesus' },
            ]}
        />
    );
}

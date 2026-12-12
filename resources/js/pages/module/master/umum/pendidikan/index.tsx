import { usePage } from '@inertiajs/react';

import DataUmum, { type Baris } from '../../../../../components/DataUmum';
import type { SharedProps } from '../../../../../types';

export default function Pendidikan({ pendidikans }: { pendidikans: Baris[] }) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <DataUmum
            bahasa={bahasa}
            judul="Pendidikan"
            judulEn="Education"
            endpoint="/datamaster/umum/pendidikan"
            baris={pendidikans}
            kolom={[
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'singkatan', label: 'Singkatan', labelEn: 'Abbreviation' },
                { key: 'level', label: 'Level', labelEn: 'Level' },
            ]}
        />
    );
}

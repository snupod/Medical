import { usePage } from '@inertiajs/react';

import DataUmum, { type Baris } from '../../../../../components/DataUmum';
import type { SharedProps } from '../../../../../types';

export default function Suku({ sukus }: { sukus: Baris[] }) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <DataUmum
            bahasa={bahasa}
            judul="Suku"
            judulEn="Ethnicity"
            endpoint="/datamaster/umum/suku"
            baris={sukus}
            kolom={[{ key: 'nama', label: 'Nama', labelEn: 'Name' }]}
        />
    );
}

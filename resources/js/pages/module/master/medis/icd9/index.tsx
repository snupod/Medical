import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { Paged, SharedProps } from '../../../../../types';

interface Props {
    baris: Paged<BarisMaster>;
    filters: { search: string };
}

export default function Icd9({ baris, filters }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="ICD-9"
            judulEn="ICD-9"
            endpoint="/datamaster/medis/icd9"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
            ]}
        />
    );
}

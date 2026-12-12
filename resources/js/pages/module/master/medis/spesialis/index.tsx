import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { Paged, SharedProps } from '../../../../../types';

interface Props {
    baris: Paged<BarisMaster>;
    filters: { search: string };
}

export default function Spesialis({ baris, filters }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Spesialis"
            judulEn="Specialist"
            endpoint="/datamaster/medis/spesialis"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
            ]}
        />
    );
}

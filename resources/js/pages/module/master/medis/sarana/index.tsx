import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { Paged, SharedProps } from '../../../../../types';

interface Props {
    baris: Paged<BarisMaster>;
    filters: { search: string };
}

export default function Sarana({ baris, filters }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Sarana"
            judulEn="Facility"
            endpoint="/datamaster/medis/sarana"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
            ]}
        />
    );
}

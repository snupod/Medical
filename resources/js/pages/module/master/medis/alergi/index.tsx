import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { Paged, SharedProps } from '../../../../../types';

interface Props {
    baris: Paged<BarisMaster>;
    filters: { search: string };
}

export default function Alergi({ baris, filters }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Alergi"
            judulEn="Allergy"
            endpoint="/datamaster/medis/alergi"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
                { key: 'jenis_alergi', label: 'Jenis Alergi', labelEn: 'Allergy Type' },
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
            ]}
        />
    );
}

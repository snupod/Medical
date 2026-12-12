import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { Paged, SharedProps } from '../../../../../types';

interface Props {
    baris: Paged<BarisMaster>;
    filters: { search: string };
}

export default function Icd10({ baris, filters }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="ICD-10"
            judulEn="ICD-10"
            endpoint="/datamaster/medis/icd10"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'perlu_rujuk', label: 'Perlu Rujuk', labelEn: 'Referral Needed', tipe: 'ya-tidak' },
            ]}
        />
    );
}

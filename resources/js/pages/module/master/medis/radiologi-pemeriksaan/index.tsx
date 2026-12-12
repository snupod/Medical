import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { Paged, SharedProps } from '../../../../../types';

interface OpsiItem {
    id: number;
    label: string;
}

interface Props {
    baris: Paged<BarisMaster>;
    filters: { search: string };
    induk: OpsiItem[];
}

export default function RadiologiPemeriksaan({ baris, filters, induk }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Pemeriksaan Radiologi"
            judulEn="Radiology Examination"
            endpoint="/datamaster/medis/radiologi-pemeriksaan"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                {
                    key: 'id_jenis',
                    label: 'Jenis',
                    labelEn: 'Type',
                    tipe: 'pilihan',
                    opsi: induk.map((o) => ({ value: String(o.id), label: o.label })),
                },
            ]}
        />
    );
}

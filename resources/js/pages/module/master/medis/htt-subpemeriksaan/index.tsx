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

export default function HttSubpemeriksaan({ baris, filters, induk }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Subpemeriksaan HTT"
            judulEn="HTT Sub-examination"
            endpoint="/datamaster/medis/htt-subpemeriksaan"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                {
                    key: 'htt_pemeriksaan_id',
                    label: 'HTT Pemeriksaan',
                    labelEn: 'HTT Examination',
                    tipe: 'pilihan',
                    opsi: induk.map((o) => ({ value: String(o.id), label: o.label })),
                },
            ]}
        />
    );
}

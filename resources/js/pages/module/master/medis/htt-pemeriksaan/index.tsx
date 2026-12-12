import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { Paged, SharedProps } from '../../../../../types';

interface Props {
    baris: Paged<BarisMaster>;
    filters: { search: string };
}

export default function HttPemeriksaan({ baris, filters }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="HTT Pemeriksaan"
            judulEn="HTT Examination"
            endpoint="/datamaster/medis/htt-pemeriksaan"
            baris={baris}
            filters={filters}
            kolom={[{ key: 'nama_pemeriksaan', label: 'Nama Pemeriksaan', labelEn: 'Examination Name' }]}
        />
    );
}

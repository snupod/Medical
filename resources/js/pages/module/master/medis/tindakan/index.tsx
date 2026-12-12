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
    kategoris: OpsiItem[];
}

export default function Tindakan({ baris, filters, kategoris }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Perawatan dan Tindakan"
            judulEn="Treatments and Actions"
            endpoint="/datamaster/medis/tindakan"
            baris={baris}
            filters={filters}
            kolom={[
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                {
                    key: 'kategori_id',
                    label: 'Kategori',
                    labelEn: 'Category',
                    tipe: 'pilihan',
                    wajib: false,
                    opsi: kategoris.map((o) => ({ value: String(o.id), label: o.label })),
                },
                { key: 'tarif_dokter', label: 'Tarif Dokter', labelEn: 'Doctor Fee', tipe: 'angka' },
                { key: 'tarif_perawat', label: 'Tarif Perawat', labelEn: 'Nurse Fee', tipe: 'angka' },
                { key: 'tarif_total', label: 'Tarif Total', labelEn: 'Total Fee', tipe: 'angka' },
            ]}
        />
    );
}

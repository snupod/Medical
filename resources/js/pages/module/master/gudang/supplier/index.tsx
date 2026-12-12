import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { SharedProps } from '../../../../../types';

interface Props {
    suppliers: BarisMaster[];
}

export default function Supplier({ suppliers }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Supplier"
            judulEn="Supplier"
            endpoint="/datamaster/gudang/supplier"
            mode="daftar"
            baris={suppliers}
            kolom={[
                { key: 'kode', label: 'Kode', labelEn: 'Code' },
                { key: 'nama', label: 'Nama', labelEn: 'Name' },
                { key: 'nama_pic', label: 'Nama PIC', labelEn: 'PIC Name', wajib: false },
                { key: 'telepon_pic', label: 'Telepon PIC', labelEn: 'PIC Phone', wajib: false },
            ]}
        />
    );
}

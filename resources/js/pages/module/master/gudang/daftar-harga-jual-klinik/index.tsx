import { usePage } from '@inertiajs/react';

import MasterCrud, { type BarisMaster } from '../../../../../components/MasterCrud';
import type { SharedProps } from '../../../../../types';

interface Props {
    daftarHargaJualsKliniks: BarisMaster[];
}

export default function DaftarHargaJualKlinik({ daftarHargaJualsKliniks }: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    return (
        <MasterCrud
            bahasa={bahasa}
            judul="Daftar Harga Jual Klinik"
            judulEn="Clinic Selling Price List"
            endpoint="/datamaster/gudang/daftar-harga-jual-klinik"
            mode="daftar"
            baris={daftarHargaJualsKliniks}
            kolom={[
                { key: 'kode_obat_alkes', label: 'Kode Obat/Alkes', labelEn: 'Medicine/Device Code', wajib: false },
                { key: 'nama_obat_alkes', label: 'Nama Obat/Alkes', labelEn: 'Medicine/Device Name' },
                { key: 'harga_dasar', label: 'Harga Dasar', labelEn: 'Base Price' },
                { key: 'harga_jual_1', label: 'Harga Jual 1', labelEn: 'Selling Price 1' },
                { key: 'harga_jual_2', label: 'Harga Jual 2', labelEn: 'Selling Price 2', wajib: false },
                { key: 'harga_jual_3', label: 'Harga Jual 3', labelEn: 'Selling Price 3', wajib: false },
                { key: 'diskon', label: 'Diskon', labelEn: 'Discount', wajib: false },
                { key: 'ppn', label: 'PPN', labelEn: 'VAT', wajib: false },
                {
                    key: 'tanggal_obat_masuk',
                    label: 'Tanggal Obat Masuk',
                    labelEn: 'Medicine Entry Date',
                    tipe: 'tanggal',
                },
            ]}
        />
    );
}

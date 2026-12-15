import { usePage } from '@inertiajs/react';

import { BarisInfo, DokumenCetak, KepalaDokumen, rupiah, tdCetak, thCetak } from '../../../components/Cetak';
import type { SharedProps } from '../../../types';

interface Kasir {
    kode_faktur: string;
    no_rawat: string | null;
    no_rm: string;
    nama: string;
    sex: string | null;
    usia: string | null;
    alamat: string | null;
    poli: string;
    dokter: string | null;
    penjamin: string;
    jenis_perawatan: string;
    tanggal: string;
    administrasi: number;
    materai: number;
    total: number;
}

interface Detail {
    nama_obat_tindakan: string;
    harga_obat_tindakan: number;
    qty_pelaksana: string;
    total: number;
}

interface Cetak {
    kasir: Kasir;
    details: Detail[];
}

interface Props {
    cetak: Cetak;
}

export default function KasirBillCetak({ cetak }: Props) {
    const k = cetak.kasir;
    const { web_setting } = usePage<SharedProps>().props;

    return (
        <DokumenCetak ukuran="A5 landscape" judul="Invoice Pembayaran Pasien">
            <KepalaDokumen nama={web_setting?.nama} alamat={web_setting?.alamat} judul="Invoice Pembayaran Pasien" />
            <div className="grid grid-cols-2 gap-x-6">
                <div className="space-y-0.5">
                    <BarisInfo label="No. Invoice" nilai={k.kode_faktur} />
                    <BarisInfo label="No. Pendaftaran" nilai={k.no_rawat} />
                    <BarisInfo label="No. pasien" nilai={k.no_rm} />
                    <BarisInfo label="Tanggal" nilai={k.tanggal} />
                </div>
                <div className="space-y-0.5">
                    <BarisInfo label="Nama" nilai={k.nama} />
                    <BarisInfo label="Jenis Kelamin" nilai={k.sex} />
                    <BarisInfo label="Penjamin" nilai={k.penjamin} />
                    <BarisInfo label="Alamat" nilai={k.alamat} />
                </div>
                <div className="space-y-0.5">
                    <BarisInfo label="Poli" nilai={k.poli} />
                    <BarisInfo label="Dokter" nilai={k.dokter} />
                    <BarisInfo label="Perawatan" nilai={k.jenis_perawatan} />
                </div>
            </div>

            <table className="mt-3 w-full border-collapse">
                <thead>
                    <tr>
                        <th className={thCetak}>Nama Tindakan / Obat</th>
                        <th className={thCetak}>Harga Tindakan / Obat</th>
                        <th className={thCetak}>Qty / Pelaksana</th>
                        <th className={thCetak}>Sub Total</th>
                    </tr>
                </thead>
                <tbody>
                    {cetak.details.map((d, i) => (
                        <tr key={i}>
                            <td className={tdCetak}>{d.nama_obat_tindakan}</td>
                            <td className={tdCetak}>{rupiah(d.harga_obat_tindakan)}</td>
                            <td className={tdCetak}>{d.qty_pelaksana}</td>
                            <td className={tdCetak}>{rupiah(d.total)}</td>
                        </tr>
                    ))}
                    {k.administrasi !== 0 ? (
                        <tr>
                            <td className={tdCetak}>Administrasi</td>
                            <td className={tdCetak}>{rupiah(k.administrasi)}</td>
                            <td className={tdCetak}>1</td>
                            <td className={tdCetak}>{rupiah(k.administrasi)}</td>
                        </tr>
                    ) : null}
                    {k.materai !== 0 ? (
                        <tr>
                            <td className={tdCetak}>Materai</td>
                            <td className={tdCetak}>{rupiah(k.materai)}</td>
                            <td className={tdCetak}>1</td>
                            <td className={tdCetak}>{rupiah(k.materai)}</td>
                        </tr>
                    ) : null}
                    <tr>
                        <th className={thCetak} colSpan={3}>
                            TOTAL
                        </th>
                        <td className={tdCetak}>{rupiah(k.total)}</td>
                    </tr>
                </tbody>
            </table>
            <p className="mt-1 text-xs italic">* Subtotal sudah termasuk diskon per item</p>
        </DokumenCetak>
    );
}

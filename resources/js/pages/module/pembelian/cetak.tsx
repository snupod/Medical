import { BarisInfo, DokumenCetak, KepalaDokumen, rupiah, tdCetak, thCetak } from '../../../components/Cetak';

interface Pembelian {
    nomor_faktur: string;
    tanggal_faktur: string | null;
    no_po_sp: string | null;
    tanggal_terima_barang: string | null;
    no_faktur_supplier: string | null;
    supplier: string | null;
    sub_total: string | null;
    ppn_total: string | null;
    materai: string | null;
    koreksi: string | null;
    total: string;
}

interface Detail {
    nama_barang: string;
    qty: number;
    harga_satuan: number;
    expired: string;
    diskon: string;
    batch: string;
    subtotal: number;
}

interface Cetak {
    pembelian: Pembelian;
    details: Detail[];
    nama_klinik: string | null;
    alamat_klinik: string | null;
    telepon_klinik: string | null;
    tanggal_jatuh_tempo: string;
    ppn_display: string;
}

interface Props {
    cetak: Cetak;
}

export default function PembelianCetak({ cetak }: Props) {
    const p = cetak.pembelian;
    const ringkasan: Array<[string, string | null]> = [
        ['Sub Total', p.sub_total],
        ['PPN', p.ppn_total],
        ['Materai', p.materai],
        ['Koreksi', p.koreksi],
        ['Total', p.total],
    ];

    return (
        <DokumenCetak ukuran="A4 portrait" judul="Tanda Terima Apotek">
            <KepalaDokumen
                nama={cetak.nama_klinik}
                alamat={cetak.alamat_klinik}
                telepon={cetak.telepon_klinik}
                judul="Tanda Terima Apotek (TT. APOTEK)"
            />
            <div className="space-y-0.5">
                <BarisInfo label="No. Faktur" nilai={p.nomor_faktur} />
                <BarisInfo label="Tanggal Faktur" nilai={p.tanggal_faktur} />
                <BarisInfo label="No. SP/PO" nilai={p.no_po_sp} />
                <BarisInfo label="Jatuh Tempo" nilai={cetak.tanggal_jatuh_tempo} />
                <BarisInfo label="Faktur Supplier" nilai={p.no_faktur_supplier} />
                <BarisInfo label="PPN" nilai={cetak.ppn_display} />
                <BarisInfo label="Supplier" nilai={p.supplier} />
                <BarisInfo label="Tanggal Terima" nilai={p.tanggal_terima_barang} />
            </div>

            <table className="mt-3 w-full border-collapse">
                <thead>
                    <tr>
                        <th className={thCetak}>Nama Barang</th>
                        <th className={thCetak}>Qty</th>
                        <th className={thCetak}>Harga.Sat</th>
                        <th className={thCetak}>Expired</th>
                        <th className={thCetak}>Disc</th>
                        <th className={thCetak}>Batch No</th>
                        <th className={thCetak}>Subtotal</th>
                    </tr>
                </thead>
                <tbody>
                    {cetak.details.map((d, i) => (
                        <tr key={i}>
                            <td className={tdCetak}>{d.nama_barang}</td>
                            <td className={tdCetak}>{d.qty}</td>
                            <td className={tdCetak}>{rupiah(d.harga_satuan)}</td>
                            <td className={tdCetak}>{d.expired}</td>
                            <td className={tdCetak}>{d.diskon}</td>
                            <td className={tdCetak}>{d.batch}</td>
                            <td className={tdCetak}>{rupiah(d.subtotal)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>

            <div className="ml-auto w-72">
                {ringkasan.map(([label, nilai]) => (
                    <BarisInfo key={label} label={label} nilai={label === 'Total' ? rupiah(nilai) : rupiah(nilai)} />
                ))}
            </div>

            <div className="mt-10 grid grid-cols-3 gap-4 text-center text-xs">
                {['Petugas Entry Apotik', 'Petugas Penerima Apotik', 'Penanggung Jawab Apotek'].map((label) => (
                    <div key={label}>
                        <div className="mx-auto mt-10 w-4/5 border-t border-black" />
                        <p className="mt-1 font-bold">{label}</p>
                    </div>
                ))}
            </div>
        </DokumenCetak>
    );
}

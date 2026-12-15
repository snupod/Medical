import { BarisInfo, DokumenCetak, KepalaDokumen, rupiah, tdCetak, thCetak } from '../../../../components/Cetak';

interface Item {
    kode_obat_alkes: string;
    nama_obat_alkes: string;
    harga_dasar: number;
    qty: number;
    expired: string | null;
}

interface Cetak {
    kode_request: string;
    nama_klinik: string;
    tanggal_request: string;
    items: Item[];
    total_invoice: number;
    web_setting: { nama: string | null; alamat: string | null; no_telp: string | null };
}

interface Props {
    cetak: Cetak;
}

export default function FakturPengirimanCetak({ cetak }: Props) {
    return (
        <DokumenCetak ukuran="A4 landscape" judul="Faktur Pengiriman Obat / Alkes">
            <KepalaDokumen
                nama={`GUDANG UTAMA ${(cetak.web_setting.nama ?? 'Omega Citra Raya').toUpperCase()}`}
                alamat={cetak.web_setting.alamat}
                telepon={cetak.web_setting.no_telp}
                judul="Faktur Pengiriman Obat / Alkes"
            />
            <p className="text-center text-xs font-bold">{cetak.kode_request}</p>
            <div className="mt-2 space-y-0.5">
                <BarisInfo label="Nama Klinik" nilai={`[${cetak.nama_klinik}]`} />
                <BarisInfo label="Tanggal Mengajukan" nilai={cetak.tanggal_request} />
                <BarisInfo label="Waktu Pengiriman" nilai={new Date().toISOString().slice(0, 16).replace('T', ' ')} />
            </div>

            <table className="mt-3 w-full border-collapse">
                <thead>
                    <tr>
                        <th className={thCetak}>No</th>
                        <th className={thCetak}>Kode Obat / Alkes</th>
                        <th className={thCetak}>Nama Obat / Alkes</th>
                        <th className={thCetak}>Harga Dasar</th>
                        <th className={thCetak}>Kuantitas</th>
                        <th className={thCetak}>Expired Obat / Alkes</th>
                    </tr>
                </thead>
                <tbody>
                    {cetak.items.map((it, i) => (
                        <tr key={i}>
                            <td className={tdCetak}>{i + 1}</td>
                            <td className={tdCetak}>{it.kode_obat_alkes}</td>
                            <td className={tdCetak}>{it.nama_obat_alkes}</td>
                            <td className={tdCetak}>{rupiah(it.harga_dasar)}</td>
                            <td className={tdCetak}>{it.qty}</td>
                            <td className={tdCetak}>{it.expired ? it.expired.slice(0, 10) : ''}</td>
                        </tr>
                    ))}
                </tbody>
            </table>

            <p className="mt-1 text-right text-xs font-bold italic">* Dimohon dicek kembali kesesuaian barang</p>
            <BarisInfo label="Jumlah Data" nilai={`${cetak.total_invoice} Data Obat / Alkes`} />

            <div className="mt-10 grid grid-cols-3 gap-4 text-center text-xs">
                {['Petugas Gudang Utama', 'Petugas Pengirim', 'Petugas Klinik'].map((label) => (
                    <div key={label}>
                        <p>{label}</p>
                        <div className="mx-auto mt-10 w-4/5 border-t border-black" />
                    </div>
                ))}
            </div>
        </DokumenCetak>
    );
}

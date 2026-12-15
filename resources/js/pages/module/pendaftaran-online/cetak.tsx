import { DokumenCetak } from '../../../components/Cetak';

interface Cetak {
    nomor_antrian: string;
    no_rm: string;
    tanggal_daftar: string;
    poli: string;
    dokter: string;
    nama_klinik: string | null;
}

interface Props {
    cetak: Cetak;
}

function Baris({ label, nilai }: { label: string; nilai: string }) {
    return (
        <div className="my-1 flex justify-between text-xs">
            <span className="w-2/5 text-stone-600">{label}</span>
            <span className="w-3/5 text-right font-bold">{nilai}</span>
        </div>
    );
}

export default function NomorAntrianCetak({ cetak }: Props) {
    return (
        <DokumenCetak ukuran="80mm 100mm" judul="Nomor Antrian">
            <div className="mx-auto w-full max-w-[80mm]">
                <p className="text-center text-sm font-bold">{cetak.nama_klinik || 'Klinik'}</p>
                <hr className="my-2 border-black" />
                <p className="my-2 text-center text-3xl font-black">{cetak.nomor_antrian}</p>
                <Baris label="No RM" nilai={cetak.no_rm} />
                <Baris label="Tanggal Daftar" nilai={cetak.tanggal_daftar} />
                <Baris label="Poli" nilai={cetak.poli} />
                <Baris label="Dokter" nilai={cetak.dokter} />
                <hr className="my-2 border-black" />
                <p className="text-center text-xs">Terima kasih, harap menunggu panggilan.</p>
            </div>
        </DokumenCetak>
    );
}

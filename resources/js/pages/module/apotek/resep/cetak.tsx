import { usePage } from '@inertiajs/react';

import { BarisInfo, DokumenCetak, KepalaDokumen } from '../../../../components/Cetak';
import type { SharedProps } from '../../../../types';

interface Obat {
    nama_obat: string;
    jumlah_diberikan: number;
    instruksi: string | null;
    signa: string | null;
    satuan_gudang: string | null;
}

interface Patient {
    no_rawat: string;
    nama: string;
    no_rm: string;
    alamat: string;
    telepon: string;
    tanggal_lahir: string | null;
    dokter: string;
    poli: string;
    created_at: string;
    obats: Obat[];
    signature?: string | null;
}

interface Props {
    patient: Patient;
}

const PERNYATAAN = [
    'Nama dan dosis obat',
    'Indikasi dan cara kerja obat',
    'Jumlah obat yang diterima',
    'Jumlah dan isi racikan sesuai',
    'Efek samping obat',
    'Penyimpanan obat',
    'Expiry Date Obat',
    'Copy resep',
];

export default function CopyResepCetak({ patient }: Props) {
    const { web_setting } = usePage<SharedProps>().props;

    return (
        <DokumenCetak ukuran="A5 portrait" judul="Copy Resep">
            <KepalaDokumen nama={web_setting?.nama} alamat={web_setting?.alamat} judul="COPY RESEP" />
            <div className="space-y-0.5">
                <BarisInfo label="Resep dari Dokter" nilai={patient.dokter} />
                <BarisInfo label="Poli" nilai={patient.poli} />
                <BarisInfo label="No. Rawat" nilai={patient.no_rawat} />
                <BarisInfo label="Nama Pasien" nilai={`${patient.nama} (${patient.no_rm})`} />
                <BarisInfo label="Alamat" nilai={patient.alamat} />
                <BarisInfo label="Tanggal" nilai={patient.created_at} />
            </div>

            <div className="mt-3 space-y-2">
                {patient.obats.map((o, i) => (
                    <div key={i} className="flex items-baseline justify-between gap-3 text-xs">
                        <span>
                            <strong>{o.nama_obat}</strong>
                            {o.instruksi ? <span> ({o.instruksi})</span> : null}
                            {o.signa ? <span> — {o.signa}</span> : null}
                        </span>
                        <span className="shrink-0 font-bold">
                            {o.jumlah_diberikan} {o.satuan_gudang ?? ''}
                        </span>
                    </div>
                ))}
                {patient.obats.length === 0 ? <p className="text-xs">—</p> : null}
            </div>

            <hr className="my-4 border-black" />
            <div className="grid grid-cols-[2fr_1fr] gap-4 text-xs">
                <div>
                    <p className="mb-2 font-bold">
                        Saya telah menerima obat dan memahami informasi yang diberikan, antara lain:
                    </p>
                    <ul className="space-y-1">
                        {PERNYATAAN.map((p) => (
                            <li key={p} className="flex items-center gap-2">
                                <span className="inline-block size-3 border border-black" />
                                {p}
                            </li>
                        ))}
                    </ul>
                </div>
                <div className="text-center">
                    <p className="font-bold">Tanda Tangan</p>
                    {patient.signature ? (
                        <img src={patient.signature} alt="Tanda tangan pasien" className="mx-auto mt-2 max-h-24" />
                    ) : (
                        <div className="mx-auto mt-16 w-4/5 border-t border-black" />
                    )}
                    <p className="mt-1">(Pasien)</p>
                    <div className="mx-auto mt-10 w-4/5 border-t border-black" />
                    <p className="mt-1">(Farmasi)</p>
                </div>
            </div>
        </DokumenCetak>
    );
}

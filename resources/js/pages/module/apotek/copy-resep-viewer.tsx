import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kirimJson } from '../../../api';
import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from '../../../components/Controls';
import { Panel, thCls } from '../../../components/Keuangan';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface ObatCopy {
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
    obats: ObatCopy[];
    signature?: string | null;
    statements?: unknown;
}

interface Props {
    title: string;
    patient?: Patient;
}

export default function CopyResepViewer(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { patient } = props;
    const [idResep, setIdResep] = useState(patient?.no_rawat ?? '');
    const [tandaTangan, setTandaTangan] = useState('');
    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);
    const [sibuk, setSibuk] = useState(false);

    const muat = () => {
        if (idResep.trim())
            router.get(
                '/apotek/copy-resep-viewer',
                { no_rawat: idResep.trim() },
                { preserveState: true, preserveScroll: true },
            );
    };

    const simpanTandaTangan = async () => {
        if (!patient) return;
        setSibuk(true);
        try {
            await kirimJson('/apotek/set-active-patient', {
                no_rawat: patient.no_rawat,
                signature: tandaTangan || undefined,
                statements: { setuju: true },
            });
            setToast({ pesan: 'Tanda tangan tersimpan.', jenis: 'sukses', kunci: Date.now() });
        } catch (e) {
            setToast({ pesan: e instanceof Error ? e.message : 'Gagal.', jenis: 'galat', kunci: Date.now() });
        } finally {
            setSibuk(false);
        }
    };

    return (
        <AppLayout>
            <Flash />
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis={toast.jenis}
                    kunci={toast.kunci}
                    labelTutup={s.galatTutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}
            <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>

            <div className="mt-4">
                <Panel judul={s.copyResepJudul}>
                    <div className="flex flex-wrap items-end gap-2 px-4 py-4">
                        <div className="min-w-52 flex-1">
                            <Field label={s.idResepLabel}>
                                <input
                                    value={idResep}
                                    onChange={(e) => setIdResep(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <button type="button" className={btnSecondary} onClick={muat}>
                            {s.muatCopyResep}
                        </button>
                    </div>

                    {patient ? (
                        <div className="border-t border-stone-100 px-4 py-4 dark:border-stone-800">
                            <div className="grid gap-2 text-sm sm:grid-cols-2 xl:grid-cols-4">
                                <p>
                                    <span className="text-stone-500">{s.pasien}: </span>
                                    <strong>{patient.nama}</strong> ({patient.no_rm})
                                </p>
                                <p>
                                    <span className="text-stone-500">{s.dokter}: </span>
                                    {patient.dokter}
                                </p>
                                <p>
                                    <span className="text-stone-500">{s.alamat}: </span>
                                    {patient.alamat}
                                </p>
                                <p>
                                    <span className="text-stone-500">{s.telepon}: </span>
                                    {patient.telepon}
                                </p>
                                <p>
                                    <span className="text-stone-500">{s.tanggalLahir}: </span>
                                    {patient.tanggal_lahir ?? '—'}
                                </p>
                                <p>
                                    <span className="text-stone-500">{s.tanggal}: </span>
                                    {patient.created_at}
                                </p>
                            </div>

                            <div className="mt-4 overflow-x-auto">
                                <table className="w-full text-left text-sm">
                                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                        <tr>
                                            <th className={thCls}>{s.namaObat}</th>
                                            <th className={`${thCls} text-right`}>{s.jumlah}</th>
                                            <th className={thCls}>{s.instruksi}</th>
                                            <th className={thCls}>{s.signa}</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {patient.obats.map((o, i) => (
                                            <tr
                                                key={i}
                                                className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                            >
                                                <td className="px-3 py-3">{o.nama_obat}</td>
                                                <td className="px-3 py-3 text-right whitespace-nowrap">
                                                    {o.jumlah_diberikan} {o.satuan_gudang ?? ''}
                                                </td>
                                                <td className="px-3 py-3">{o.instruksi ?? '—'}</td>
                                                <td className="px-3 py-3">{o.signa ?? '—'}</td>
                                            </tr>
                                        ))}
                                        {patient.obats.length === 0 ? (
                                            <tr>
                                                <td colSpan={4} className="px-4 py-8 text-center text-stone-500">
                                                    {s.belumAdaData}
                                                </td>
                                            </tr>
                                        ) : null}
                                    </tbody>
                                </table>
                            </div>

                            <div className="mt-4 flex flex-wrap items-end gap-2">
                                <div className="min-w-56 flex-1">
                                    <Field label={s.tandaTanganLabel} hint={patient.signature ?? undefined}>
                                        <input
                                            value={tandaTangan}
                                            onChange={(e) => setTandaTangan(e.target.value)}
                                            placeholder="Data tanda tangan (data URL)"
                                            className={inputCls}
                                        />
                                    </Field>
                                </div>
                                <button
                                    type="button"
                                    className={btnPrimary}
                                    disabled={sibuk}
                                    onClick={simpanTandaTangan}
                                >
                                    {sibuk ? s.memproses : s.simpan}
                                </button>
                                <a
                                    href={`/apotek/resep/${encodeURIComponent(patient.no_rawat)}/cetak`}
                                    target="_blank"
                                    rel="noreferrer"
                                    className={btnSecondary}
                                >
                                    Cetak Copy Resep
                                </a>
                            </div>
                        </div>
                    ) : (
                        <p className="border-t border-stone-100 px-4 py-8 text-center text-sm text-stone-500 dark:border-stone-800">
                            {s.belumAdaData}
                        </p>
                    )}
                </Panel>
            </div>
        </AppLayout>
    );
}

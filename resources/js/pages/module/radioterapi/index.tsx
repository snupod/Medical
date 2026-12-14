import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface BarisRadio {
    id: number;
    pasien_id: number;
    nama_pasien: string | null;
    no_rm: string | null;
    tanggal: string;
    fraksi_ke: number;
    dosis_gray: number;
    jenis: string;
    status: string;
    catatan: string | null;
}

interface PasienOpsi {
    id: number;
    nama: string;
    no_rm: string;
}

interface Props {
    daftar: BarisRadio[];
    pasiens?: PasienOpsi[];
}

export default function Radioterapi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehJadwal = page.props.auth.permissions.includes('radioterapi.jadwal');
    const adaPasien = (props.pasiens?.length ?? 0) > 0;

    const [pasienId, setPasienId] = useState('');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [fraksiKe, setFraksiKe] = useState('1');
    const [dosisGray, setDosisGray] = useState('');
    const [jenis, setJenis] = useState('eksternal');
    const [catatan, setCatatan] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const labelJenis: Record<string, string> = {
        eksternal: s.jenisEksternal,
        braki: s.jenisBraki,
        nuklir: s.jenisNuklir,
    };

    const simpan = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/radioterapi',
            {
                pasien_id: pasienId === '' ? null : Number(pasienId),
                tanggal,
                fraksi_ke: fraksiKe === '' ? null : Number(fraksiKe),
                dosis_gray: dosisGray === '' ? null : Number(dosisGray),
                jenis,
                catatan: catatan || null,
            },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.judulRadioterapi}</h1>
                </div>
                <Flash />

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Field label={adaPasien ? s.pasien : s.pasienId} error={galat.pasien_id}>
                            {adaPasien ? (
                                <select
                                    required
                                    value={pasienId}
                                    onChange={(e) => setPasienId(e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {(props.pasiens ?? []).map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.no_rm} — {p.nama}
                                        </option>
                                    ))}
                                </select>
                            ) : (
                                <input
                                    type="number"
                                    min={1}
                                    required
                                    value={pasienId}
                                    onChange={(e) => setPasienId(e.target.value)}
                                    className={inputCls}
                                />
                            )}
                        </Field>
                        <Field label={s.tanggal} error={galat.tanggal}>
                            <input
                                type="date"
                                required
                                value={tanggal}
                                onChange={(e) => setTanggal(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.fraksiKe} error={galat.fraksi_ke}>
                            <input
                                type="number"
                                min={1}
                                required
                                value={fraksiKe}
                                onChange={(e) => setFraksiKe(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.dosisGray} error={galat.dosis_gray}>
                            <input
                                type="number"
                                step="any"
                                min={0.0001}
                                required
                                value={dosisGray}
                                onChange={(e) => setDosisGray(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.jenis} error={galat.jenis}>
                            <select value={jenis} onChange={(e) => setJenis(e.target.value)} className={inputCls}>
                                {Object.keys(labelJenis).map((j) => (
                                    <option key={j} value={j}>
                                        {labelJenis[j]}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <div className="sm:col-span-2">
                            <Field label={s.catatan} error={galat.catatan}>
                                <input
                                    value={catatan}
                                    onChange={(e) => setCatatan(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                    </div>
                    {bolehJadwal ? (
                        <div className="mt-4 flex items-center justify-end">
                            <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    ) : null}
                </section>

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[12%]" />
                            <col className="w-[20%]" />
                            <col className="w-[10%]" />
                            <col className="w-[12%]" />
                            <col className="w-[12%]" />
                            <col className="w-[12%]" />
                            <col />
                            <col className="w-[16%]" />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.tanggal}</th>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>{s.fraksiKe}</th>
                                <th className={th}>{s.dosisGray}</th>
                                <th className={th}>{s.jenis}</th>
                                <th className={th}>{s.status}</th>
                                <th className={th}>{s.catatan}</th>
                                <th className={`${th} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.daftar.map((d) => (
                                <tr
                                    key={d.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{d.tanggal.slice(0, 10)}</td>
                                    <td className="px-3 py-3 break-words">
                                        {d.nama_pasien ?? '—'}
                                        {d.no_rm ? ` (${d.no_rm})` : ''}
                                    </td>
                                    <td className="px-3 py-3">{d.fraksi_ke}</td>
                                    <td className="px-3 py-3">{d.dosis_gray}</td>
                                    <td className="px-3 py-3 break-words">{labelJenis[d.jenis] ?? d.jenis}</td>
                                    <td className="px-3 py-3 break-words">{d.status}</td>
                                    <td className="px-3 py-3 break-words text-stone-600 dark:text-stone-300">
                                        {d.catatan || '—'}
                                    </td>
                                    <td className="px-3 py-3 text-right">
                                        {bolehJadwal && d.status === 'terjadwal' ? (
                                            <span className="flex justify-end gap-1.5">
                                                <button
                                                    type="button"
                                                    className={btnSecondary}
                                                    onClick={() =>
                                                        router.post(
                                                            `/radioterapi/${d.id}/selesai`,
                                                            {},
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                >
                                                    {s.selesaiVisite}
                                                </button>
                                                <button
                                                    type="button"
                                                    className="inline-flex items-center justify-center gap-2 rounded-md border border-red-300 bg-white px-4 py-2 text-sm font-medium text-red-700 shadow-sm hover:bg-red-50 dark:border-red-900 dark:bg-stone-800 dark:hover:bg-red-950/40"
                                                    onClick={() =>
                                                        router.post(
                                                            `/radioterapi/${d.id}/batal`,
                                                            {},
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                >
                                                    {s.batalVisite}
                                                </button>
                                            </span>
                                        ) : (
                                            '—'
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {props.daftar.length === 0 ? (
                                <tr>
                                    <td colSpan={8} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </section>
            </div>
        </AppLayout>
    );
}

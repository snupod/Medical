import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface BarisAntrean {
    id: number;
    pasien_id: number;
    nama_pasien: string | null;
    no_rm: string | null;
    organ: string;
    gol_darah: string | null;
    tanggal_daftar: string;
    status: string;
    prioritas: number;
}

interface PasienOpsi {
    id: number;
    nama: string;
    no_rm: string;
}

interface Props {
    antreans: BarisAntrean[];
    pasiens?: PasienOpsi[];
}

export default function Transplantasi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehBuat = page.props.auth.permissions.includes('transplantasi.create');
    const adaPasien = (props.pasiens?.length ?? 0) > 0;

    const labelOrgan: Record<string, string> = {
        ginjal: s.organGinjal,
        hati: s.organHati,
        jantung: s.organJantung,
        paru: s.organParu,
    };

    const [pasienId, setPasienId] = useState('');
    const [organ, setOrgan] = useState('ginjal');
    const [golDarah, setGolDarah] = useState('');
    const [tanggalDaftar, setTanggalDaftar] = useState(() => new Date().toISOString().slice(0, 10));
    const [prioritas, setPrioritas] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const [organCocok, setOrganCocok] = useState('ginjal');
    const [golDarahCocok, setGolDarahCocok] = useState('');
    const [galatCocok, setGalatCocok] = useState<Record<string, string>>({});
    const [mencocokkan, setMencocokkan] = useState(false);

    const daftar = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/transplantasi',
            {
                pasien_id: pasienId === '' ? null : Number(pasienId),
                organ,
                gol_darah: golDarah || null,
                tanggal_daftar: tanggalDaftar,
                prioritas: prioritas === '' ? null : Number(prioritas),
            },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const cocokkan = () => {
        setMencocokkan(true);
        setGalatCocok({});
        router.post(
            '/transplantasi/cocokkan',
            {
                organ: organCocok,
                gol_darah: golDarahCocok || null,
            },
            {
                preserveScroll: true,
                onError: (e) => setGalatCocok(e),
                onFinish: () => setMencocokkan(false),
            },
        );
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    const pilihanOrgan = (nilai: string, onUbah: (v: string) => void) => (
        <select value={nilai} onChange={(e) => onUbah(e.target.value)} className={inputCls}>
            {Object.keys(labelOrgan).map((o) => (
                <option key={o} value={o}>
                    {labelOrgan[o]}
                </option>
            ))}
        </select>
    );

    return (
        <AppLayout>
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.judulTransplantasi}</h1>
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
                        <Field label={s.organ} error={galat.organ}>
                            {pilihanOrgan(organ, setOrgan)}
                        </Field>
                        <Field label={s.goldar} error={galat.gol_darah}>
                            <input
                                maxLength={5}
                                value={golDarah}
                                onChange={(e) => setGolDarah(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.tanggalDaftar} error={galat.tanggal_daftar}>
                            <input
                                type="date"
                                required
                                value={tanggalDaftar}
                                onChange={(e) => setTanggalDaftar(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.prioritas} error={galat.prioritas}>
                            <input
                                type="number"
                                min={0}
                                value={prioritas}
                                onChange={(e) => setPrioritas(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    {bolehBuat ? (
                        <div className="mt-4 flex items-center justify-end">
                            <button type="button" className={btnPrimary} onClick={daftar} disabled={mengirim}>
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    ) : null}
                </section>

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.cocokkanDonor}</h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Field label={s.organ} error={galatCocok.organ}>
                            {pilihanOrgan(organCocok, setOrganCocok)}
                        </Field>
                        <Field label={s.goldar} error={galatCocok.gol_darah}>
                            <input
                                maxLength={5}
                                value={golDarahCocok}
                                onChange={(e) => setGolDarahCocok(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    {bolehBuat ? (
                        <div className="mt-4 flex items-center justify-end">
                            <button type="button" className={btnSecondary} onClick={cocokkan} disabled={mencocokkan}>
                                {mencocokkan ? s.memproses : s.cocokkanDonor}
                            </button>
                        </div>
                    ) : null}
                </section>

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[24%]" />
                            <col className="w-[14%]" />
                            <col className="w-[14%]" />
                            <col className="w-[16%]" />
                            <col className="w-[12%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>{s.organ}</th>
                                <th className={th}>{s.goldar}</th>
                                <th className={th}>{s.tanggalDaftar}</th>
                                <th className={th}>{s.prioritas}</th>
                                <th className={th}>{s.status}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.antreans.map((a) => (
                                <tr
                                    key={a.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 break-words">
                                        {a.nama_pasien ?? '—'}
                                        {a.no_rm ? ` (${a.no_rm})` : ''}
                                    </td>
                                    <td className="px-3 py-3 break-words">{labelOrgan[a.organ] ?? a.organ}</td>
                                    <td className="px-3 py-3">{a.gol_darah || '—'}</td>
                                    <td className="px-3 py-3 whitespace-nowrap">{a.tanggal_daftar.slice(0, 10)}</td>
                                    <td className="px-3 py-3">{a.prioritas}</td>
                                    <td className="px-3 py-3 break-words">{a.status}</td>
                                </tr>
                            ))}
                            {props.antreans.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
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

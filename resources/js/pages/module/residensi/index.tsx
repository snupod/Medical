import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisLogbook {
    id: number;
    kegiatan: string;
    diverifikasi: boolean;
}

interface BarisJadwal {
    id: number;
    residen_id: number;
    pembimbing_id: number | null;
    unit: string;
    tanggal: string;
    status: string;
    logbooks: BarisLogbook[];
}

interface Props {
    jadwals: Paged<BarisJadwal>;
}

export default function Residensi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehBuat = page.props.auth.permissions.includes('residensi.create');
    const bolehVerifikasi = page.props.auth.permissions.includes('residensi.verifikasi');
    const { jadwals } = props;

    const [residenId, setResidenId] = useState('');
    const [pembimbingId, setPembimbingId] = useState('');
    const [unit, setUnit] = useState('');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [status, setStatus] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);
    const [memverifikasiId, setMemverifikasiId] = useState<number | null>(null);

    const jadwalkan = () => {
        if (!residenId || !unit || !tanggal) return;
        setMengirim(true);
        setGalat({});
        router.post(
            '/residensi',
            {
                residen_id: Number(residenId),
                pembimbing_id: pembimbingId === '' ? null : Number(pembimbingId),
                unit,
                tanggal,
                status: status || null,
            },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const verifikasi = (logbookId: number) => {
        setMemverifikasiId(logbookId);
        router.post(
            `/residensi/logbook/${logbookId}/verifikasi`,
            {},
            {
                preserveScroll: true,
                onFinish: () => setMemverifikasiId(null),
            },
        );
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.residensiJudul}</h1>
                    <p className="mt-1 text-sm text-stone-500">{s.jumlahData.replace('{n}', String(jadwals.total))}</p>
                </div>

                {bolehBuat ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="text-sm font-semibold">{s.jadwalkanResiden}</h2>
                        <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                            <Field label={s.residenId} error={galat.residen_id}>
                                <input
                                    type="number"
                                    min={1}
                                    required
                                    value={residenId}
                                    onChange={(e) => setResidenId(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.pembimbingId} error={galat.pembimbing_id}>
                                <input
                                    type="number"
                                    min={1}
                                    value={pembimbingId}
                                    onChange={(e) => setPembimbingId(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.unitLabel} error={galat.unit}>
                                <input
                                    required
                                    maxLength={100}
                                    value={unit}
                                    onChange={(e) => setUnit(e.target.value)}
                                    className={inputCls}
                                />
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
                            <Field label={s.status} error={galat.status}>
                                <input
                                    value={status}
                                    onChange={(e) => setStatus(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="mt-4 flex items-center justify-end">
                            <button className={btnPrimary} onClick={jadwalkan} disabled={mengirim}>
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </section>
                ) : null}

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[13%]" />
                            <col className="w-[15%]" />
                            <col className="w-[11%]" />
                            <col className="w-[12%]" />
                            <col className="w-[11%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.tanggal}</th>
                                <th className={th}>{s.unitLabel}</th>
                                <th className={th}>{s.residenId}</th>
                                <th className={th}>{s.pembimbingId}</th>
                                <th className={th}>{s.status}</th>
                                <th className={th}>{s.logbookJudul}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {jadwals.data.map((j) => (
                                <tr
                                    key={j.id}
                                    className="border-b border-stone-100 align-top last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{j.tanggal.slice(0, 10)}</td>
                                    <td className="px-3 py-3 break-words">{j.unit}</td>
                                    <td className="px-3 py-3">{j.residen_id}</td>
                                    <td className="px-3 py-3">{j.pembimbing_id ?? '—'}</td>
                                    <td className="px-3 py-3 break-words">{j.status}</td>
                                    <td className="px-3 py-3">
                                        {j.logbooks.length === 0 ? (
                                            '—'
                                        ) : (
                                            <ul className="space-y-1.5">
                                                {j.logbooks.map((l) => (
                                                    <li key={l.id} className="flex flex-wrap items-center gap-1.5">
                                                        <span className="break-words">{l.kegiatan}</span>
                                                        {l.diverifikasi ? (
                                                            <span className="rounded-full bg-emerald-50 px-2 py-0.5 text-xs font-medium text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200">
                                                                {s.statusTerverifikasi}
                                                            </span>
                                                        ) : bolehVerifikasi ? (
                                                            <button
                                                                type="button"
                                                                className={btnSecondary}
                                                                onClick={() => verifikasi(l.id)}
                                                                disabled={memverifikasiId === l.id}
                                                            >
                                                                {s.verifikasi}
                                                            </button>
                                                        ) : (
                                                            <span className="rounded-full bg-amber-50 px-2 py-0.5 text-xs font-medium text-amber-700 dark:bg-amber-900/40 dark:text-amber-200">
                                                                {s.statusBelum}
                                                            </span>
                                                        )}
                                                    </li>
                                                ))}
                                            </ul>
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {jadwals.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                        <span>
                            {s.halamanDari
                                .replace('{a}', String(jadwals.current_page))
                                .replace('{b}', String(jadwals.last_page))
                                .replace('{n}', String(jadwals.total))}
                        </span>
                        <NomorHalaman
                            aktif={jadwals.current_page}
                            total={jadwals.last_page}
                            onPilih={(n) => router.visit(`/residensi?page=${n}`, { preserveScroll: true })}
                        />
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}

import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisPenelitian {
    id: number;
    judul: string;
    status: string;
    tanggal_mulai: string | null;
    tanggal_selesai: string | null;
    catatan: string | null;
}

interface Props {
    penelitians: Paged<BarisPenelitian>;
}

const STATUS_PENELITIAN = ['draft', 'berjalan', 'selesai'] as const;

export default function Penelitian(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehBuat = page.props.auth.permissions.includes('penelitian.create');
    const { penelitians } = props;

    const labelStatus: Record<string, string> = {
        draft: s.statusPenelitianDraft,
        berjalan: s.statusPenelitianBerjalan,
        selesai: s.selesai,
    };

    const [judul, setJudul] = useState('');
    const [catatan, setCatatan] = useState('');
    const [galatBuat, setGalatBuat] = useState<Record<string, string>>({});
    const [mengirimBuat, setMengirimBuat] = useState(false);

    const [statusBaris, setStatusBaris] = useState<Record<number, { status: string; tanggal_selesai: string }>>({});
    const [galatStatus, setGalatStatus] = useState<Record<number, Record<string, string>>>({});
    const [mengirimStatusId, setMengirimStatusId] = useState<number | null>(null);

    const buat = () => {
        if (!judul) return;
        setMengirimBuat(true);
        setGalatBuat({});
        router.post(
            '/penelitian',
            {
                judul,
                catatan: catatan || null,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setJudul('');
                    setCatatan('');
                },
                onError: (e) => setGalatBuat(e),
                onFinish: () => setMengirimBuat(false),
            },
        );
    };

    const nilaiStatus = (p: BarisPenelitian) => statusBaris[p.id]?.status ?? p.status;
    const nilaiTanggalSelesai = (p: BarisPenelitian) =>
        statusBaris[p.id]?.tanggal_selesai ?? p.tanggal_selesai?.slice(0, 10) ?? '';

    const ubahStatus = (p: BarisPenelitian) => {
        setMengirimStatusId(p.id);
        setGalatStatus((g) => ({ ...g, [p.id]: {} }));
        router.post(
            `/penelitian/${p.id}/status`,
            {
                status: nilaiStatus(p),
                tanggal_selesai: nilaiTanggalSelesai(p) || null,
            },
            {
                preserveScroll: true,
                onError: (e) => setGalatStatus((g) => ({ ...g, [p.id]: e })),
                onFinish: () => setMengirimStatusId(null),
            },
        );
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
    const galatCls = 'mt-1 block text-xs font-medium text-red-700';

    return (
        <AppLayout>
            <Flash />
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.penelitianJudul}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.jumlahData.replace('{n}', String(penelitians.total))}
                    </p>
                </div>

                {bolehBuat ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="text-sm font-semibold">{s.buatUsulan}</h2>
                        <div className="mt-4 grid gap-4 sm:grid-cols-2">
                            <Field label={s.judul} error={galatBuat.judul}>
                                <input
                                    required
                                    maxLength={200}
                                    value={judul}
                                    onChange={(e) => setJudul(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.catatan} error={galatBuat.catatan}>
                                <textarea
                                    rows={2}
                                    value={catatan}
                                    onChange={(e) => setCatatan(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="mt-4 flex items-center justify-end">
                            <button className={btnPrimary} onClick={buat} disabled={mengirimBuat || !judul}>
                                {mengirimBuat ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </section>
                ) : null}

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[28%]" />
                            <col className="w-[13%]" />
                            <col className="w-[15%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.judul}</th>
                                <th className={th}>{s.status}</th>
                                <th className={th}>{s.tanggalSelesai}</th>
                                <th className={th}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {penelitians.data.map((p) => {
                                const pilihan = (STATUS_PENELITIAN as readonly string[]).includes(p.status)
                                    ? STATUS_PENELITIAN
                                    : [p.status, ...STATUS_PENELITIAN];
                                const galat = galatStatus[p.id] ?? {};
                                return (
                                    <tr
                                        key={p.id}
                                        className="border-b border-stone-100 align-top last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                    >
                                        <td className="px-3 py-3 break-words">{p.judul}</td>
                                        <td className="px-3 py-3 break-words">{labelStatus[p.status] ?? p.status}</td>
                                        <td className="px-3 py-3 whitespace-nowrap">
                                            {p.tanggal_selesai?.slice(0, 10) ?? '—'}
                                        </td>
                                        <td className="px-3 py-3">
                                            {bolehBuat ? (
                                                <div className="flex flex-wrap items-start gap-2">
                                                    <span>
                                                        <select
                                                            value={nilaiStatus(p)}
                                                            onChange={(e) =>
                                                                setStatusBaris((g) => ({
                                                                    ...g,
                                                                    [p.id]: {
                                                                        status: e.target.value,
                                                                        tanggal_selesai: nilaiTanggalSelesai(p),
                                                                    },
                                                                }))
                                                            }
                                                            aria-label={s.status}
                                                            className={inputCls}
                                                        >
                                                            {pilihan.map((st) => (
                                                                <option key={st} value={st}>
                                                                    {labelStatus[st] ?? st}
                                                                </option>
                                                            ))}
                                                        </select>
                                                        {galat.status ? (
                                                            <span className={galatCls}>{galat.status}</span>
                                                        ) : null}
                                                    </span>
                                                    <span>
                                                        <input
                                                            type="date"
                                                            value={nilaiTanggalSelesai(p)}
                                                            onChange={(e) =>
                                                                setStatusBaris((g) => ({
                                                                    ...g,
                                                                    [p.id]: {
                                                                        status: nilaiStatus(p),
                                                                        tanggal_selesai: e.target.value,
                                                                    },
                                                                }))
                                                            }
                                                            aria-label={s.tanggalSelesai}
                                                            className={inputCls}
                                                        />
                                                        {galat.tanggal_selesai ? (
                                                            <span className={galatCls}>{galat.tanggal_selesai}</span>
                                                        ) : null}
                                                    </span>
                                                    <button
                                                        type="button"
                                                        className={btnSecondary}
                                                        onClick={() => ubahStatus(p)}
                                                        disabled={mengirimStatusId === p.id}
                                                    >
                                                        {s.ubah}
                                                    </button>
                                                </div>
                                            ) : (
                                                '—'
                                            )}
                                        </td>
                                    </tr>
                                );
                            })}
                            {penelitians.data.length === 0 ? (
                                <tr>
                                    <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                        <span>
                            {s.halamanDari
                                .replace('{a}', String(penelitians.current_page))
                                .replace('{b}', String(penelitians.last_page))
                                .replace('{n}', String(penelitians.total))}
                        </span>
                        <NomorHalaman
                            aktif={penelitians.current_page}
                            total={penelitians.last_page}
                            onPilih={(n) => router.visit(`/penelitian?page=${n}`, { preserveScroll: true })}
                        />
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}

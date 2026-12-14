import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { rupiah } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Kosong {
    id: number;
    nama_tempat_tidur: string;
    tarif_harian: number | null;
    nama_kamar: string;
    kelas: number;
    nama_ruangan: string;
    jenis_ruang: string;
}

interface Permintaan {
    id: number;
    kelas_direncanakan: number | null;
    kelas_alternatif: number | null;
    prioritas: number;
    nama_pasien: string | null;
    status: string;
    tempat_tidur_id: number | null;
}

interface Props {
    kosong: Kosong[];
    jumlahPerJenis: Record<string, number>;
    totalKosong: number;
    permintaan: Permintaan[];
}

const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
const td = 'px-3 py-3';
const wadahTabel =
    'overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900';

export default function TempatTidur(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const t = (kunci: string, cadangan: string) => (s as unknown as Record<string, string>)[kunci] ?? cadangan;
    const izin = page.props.auth.permissions;
    const bolehPlanning = izin.includes('rawat_inap.planning');
    const bolehMutasi = izin.includes('rawat_inap.mutasi');

    const [pilihan, setPilihan] = useState<Record<number, string>>({});
    const [prosesId, setProsesId] = useState<number | null>(null);

    const [targetLepas, setTargetLepas] = useState<Permintaan | null>(null);
    const [alasan, setAlasan] = useState('');
    const [galatLepas, setGalatLepas] = useState<Record<string, string>>({});
    const [memprosesLepas, setMemprosesLepas] = useState(false);

    const opsiTidur = (k: Kosong) => `${k.nama_ruangan} · ${k.nama_kamar} · ${k.nama_tempat_tidur}`;

    const kohirkan = (p: Permintaan) => {
        const tidur = pilihan[p.id];
        if (!tidur) return;
        setProsesId(p.id);
        router.post(
            '/rawat-inap/tempat-tidur/kohirkan',
            { permintaan_id: p.id, tempat_tidur_id: Number(tidur) },
            {
                preserveScroll: true,
                onFinish: () => setProsesId(null),
                onSuccess: () => setPilihan((lama) => ({ ...lama, [p.id]: '' })),
            },
        );
    };

    const bukaLepas = (p: Permintaan) => {
        if (p.status !== 'dipenuhi') return;
        setTargetLepas(p);
        setAlasan('');
        setGalatLepas({});
    };

    const kirimLepas = () => {
        if (!targetLepas) return;
        if (alasan.trim().length < 5) {
            setGalatLepas({ alasan: t('alasanMinimal5', 'Alasan minimal 5 karakter.') });
            return;
        }
        setMemprosesLepas(true);
        setGalatLepas({});
        router.post(
            '/rawat-inap/tempat-tidur/lepas',
            { permintaan_id: targetLepas.id, alasan: alasan.trim() },
            {
                preserveScroll: true,
                onError: (e) => setGalatLepas(e),
                onSuccess: () => setTargetLepas(null),
                onFinish: () => setMemprosesLepas(false),
            },
        );
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{t('papanTempatTidur', 'Papan Tempat Tidur')}</h1>
            <p className="mt-1 text-sm text-stone-500">
                {s.tempatTidurKosong}: {props.totalKosong}
                {Object.entries(props.jumlahPerJenis).map(([jenis, n]) => (
                    <span key={jenis}>
                        {' '}
                        · {jenis}: {n}
                    </span>
                ))}
            </p>

            <section className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                {props.kosong.map((k) => (
                    <article
                        key={k.id}
                        className="rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900"
                    >
                        <div className="flex items-start justify-between gap-2">
                            <h2 className="font-semibold break-words">{k.nama_tempat_tidur}</h2>
                            <span className="inline-flex shrink-0 rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-medium whitespace-nowrap text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200">
                                {s.kosong}
                            </span>
                        </div>
                        <p className="mt-1 text-sm break-words text-stone-600 dark:text-stone-300">
                            {k.nama_ruangan} · {k.nama_kamar}
                        </p>
                        <p className="mt-1 text-xs break-words text-stone-500">
                            {s.kelas} {k.kelas} · {k.jenis_ruang}
                            {k.tarif_harian != null ? (
                                <>
                                    {' '}
                                    · {rupiah(k.tarif_harian)}/{s.hari}
                                </>
                            ) : null}
                        </p>
                    </article>
                ))}
                {props.kosong.length === 0 ? (
                    <p className="text-sm text-stone-500 sm:col-span-2 lg:col-span-3 xl:col-span-4">{s.belumAdaData}</p>
                ) : null}
            </section>

            <section className={`${wadahTabel} mt-4`}>
                <h2 className="border-b border-stone-100 px-4 py-3 text-sm font-semibold dark:border-stone-800">
                    {t('permintaanTempatTidur', 'Permintaan Tempat Tidur')} · {props.permintaan.length}
                </h2>
                <div className="overflow-x-auto">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[18%]" />
                            <col className="w-[11%]" />
                            <col className="w-[11%]" />
                            <col className="w-[9%]" />
                            <col className="w-[36%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>{t('kelasDirencanakan', 'Kelas Direncanakan')}</th>
                                <th className={th}>{t('kelasAlternatif', 'Kelas Alternatif')}</th>
                                <th className={th}>{s.priority}</th>
                                <th className={th}>{s.tempatTidur}</th>
                                <th className={`${th} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.permintaan.map((p) => (
                                <tr
                                    key={p.id}
                                    className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className={`${td} font-medium break-words`}>{p.nama_pasien ?? '—'}</td>
                                    <td className={td}>{p.kelas_direncanakan ?? '—'}</td>
                                    <td className={td}>{p.kelas_alternatif ?? '—'}</td>
                                    <td className={td}>{p.prioritas}</td>
                                    <td className={td}>
                                        {p.status === 'dipenuhi' ? (
                                            <span className="inline-flex rounded-full bg-sky-50 px-2 py-0.5 text-[11px] font-medium whitespace-nowrap text-sky-700 dark:bg-sky-900/40 dark:text-sky-200">
                                                {s.terisi}
                                            </span>
                                        ) : bolehPlanning ? (
                                            <span className="flex flex-wrap items-center gap-1.5">
                                                <select
                                                    value={pilihan[p.id] ?? ''}
                                                    onChange={(e) =>
                                                        setPilihan((lama) => ({ ...lama, [p.id]: e.target.value }))
                                                    }
                                                    aria-label={t('pilihTempatTidur', 'Pilih tempat tidur')}
                                                    className={`${inputCls} min-w-44 flex-1`}
                                                >
                                                    <option value="">{s.pilih}</option>
                                                    {props.kosong.map((k) => (
                                                        <option key={k.id} value={k.id}>
                                                            {opsiTidur(k)}
                                                        </option>
                                                    ))}
                                                </select>
                                                <button
                                                    type="button"
                                                    className={btnSecondary}
                                                    disabled={!pilihan[p.id] || prosesId === p.id}
                                                    onClick={() => kohirkan(p)}
                                                >
                                                    {s.kohirkan}
                                                </button>
                                            </span>
                                        ) : (
                                            '—'
                                        )}
                                    </td>
                                    <td className={td}>
                                        {bolehMutasi && p.status === 'dipenuhi' ? (
                                            <span className="flex justify-end">
                                                <button
                                                    type="button"
                                                    className={btnSecondary}
                                                    onClick={() => bukaLepas(p)}
                                                >
                                                    {t('lepas', 'Lepas')}
                                                </button>
                                            </span>
                                        ) : (
                                            '—'
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {props.permintaan.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
            </section>

            {targetLepas ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setTargetLepas(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={t('lepas', 'Lepas')}
                        className="w-full max-w-md overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h3 className="font-semibold">
                                {t('lepas', 'Lepas')} — {targetLepas.nama_pasien ?? ''}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setTargetLepas(null)}
                                aria-label={s.galatTutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <form
                            className="grid gap-4 px-5 py-4"
                            onSubmit={(e) => {
                                e.preventDefault();
                                kirimLepas();
                            }}
                        >
                            <Field
                                label={t('alasan', 'Alasan')}
                                hint={t('alasanMinimal5', 'Alasan minimal 5 karakter.')}
                                error={galatLepas.alasan}
                            >
                                <textarea
                                    required
                                    minLength={5}
                                    rows={3}
                                    value={alasan}
                                    onChange={(e) => setAlasan(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <div className="flex items-center justify-end gap-2">
                                <button type="button" className={btnSecondary} onClick={() => setTargetLepas(null)}>
                                    {s.batal}
                                </button>
                                <button type="submit" className={btnPrimary} disabled={memprosesLepas}>
                                    {memprosesLepas ? s.memproses : t('lepas', 'Lepas')}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}

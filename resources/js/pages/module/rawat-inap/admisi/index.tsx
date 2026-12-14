import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { kelasAksiKecil } from '../../../../components/Pelayanan';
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

interface Kunjungan {
    id: number;
    nomor_register: string | null;
    pasien_id: number;
    tanggal_kujungan: string | null;
    pasien: { id: number; nama: string; no_rm: string } | null;
}

interface AdmisiBaris {
    id: number;
    pendaftaran_id: number;
    pasien: { id: number; nama: string; no_rm: string } | null;
    dokter: { id: number; nama: string } | null;
    tempatTidur: { id: number; nama_tempat_tidur: string } | null;
    kelas: number | null;
    tanggal_masuk: string | null;
    tanggal_keluar: string | null;
    cara_keluar: string | null;
    kondisi_keluar: string | null;
    status: string;
}

interface CaraKeluarOpsi {
    value: string;
    label: string;
}

interface Props {
    dirawat: AdmisiBaris[];
    riwayat: AdmisiBaris[];
    kosong: Kosong[];
    kunjungans: Kunjungan[];
    caraKeluar: CaraKeluarOpsi[];
    /** Opsional agar aman bila backend lama belum menyertakan daftar dokter. */
    dokters?: { id: number; nama: string }[];
}

const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
const td = 'px-3 py-3';
const wadahTabel =
    'overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900';

function tampilTanggal(v: string | null): string {
    return v ? v.slice(0, 16).replace('T', ' ') : '—';
}

export default function Admisi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    // Key baru belum ada di bahasa.ts: pakai teks id cadangan sampai key ditambah (lihat laporan).
    const t = (kunci: string, cadangan: string) => (s as unknown as Record<string, string>)[kunci] ?? cadangan;
    const bolehAdmisi = page.props.auth.permissions.includes('rawat_inap.admisi');
    const adaDokter = (props.dokters?.length ?? 0) > 0;

    const [form, setForm] = useState({
        pendaftaran_id: '',
        tempat_tidur_id: '',
        dokter_id: '',
        kelas: '',
        tanggal_masuk: '',
    });
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [memproses, setMemproses] = useState(false);
    const galatTampil: Record<string, string> = { ...page.props.errors, ...galat };

    const [targetPulang, setTargetPulang] = useState<AdmisiBaris | null>(null);
    const [pulang, setPulang] = useState({ cara_keluar: '', kondisi_keluar: '', tanggal_keluar: '' });
    const [galatPulang, setGalatPulang] = useState<Record<string, string>>({});
    const [memprosesPulang, setMemprosesPulang] = useState(false);

    const labelCara = (nilai: string | null) => props.caraKeluar.find((c) => c.value === nilai)?.label ?? nilai ?? '—';

    const kirimAdmisi = () => {
        const data: {
            pendaftaran_id: number;
            tempat_tidur_id: number;
            dokter_id: number | null;
            kelas?: number;
            tanggal_masuk?: string;
        } = {
            pendaftaran_id: Number(form.pendaftaran_id),
            tempat_tidur_id: Number(form.tempat_tidur_id),
            dokter_id: form.dokter_id ? Number(form.dokter_id) : null,
        };
        if (form.kelas) data.kelas = Number(form.kelas);
        if (form.tanggal_masuk) data.tanggal_masuk = new Date(form.tanggal_masuk).toISOString();
        setMemproses(true);
        router.post('/rawat-inap/admisi', data, {
            preserveScroll: true,
            onError: (e) => setGalat(e),
            onSuccess: () =>
                setForm({ pendaftaran_id: '', tempat_tidur_id: '', dokter_id: '', kelas: '', tanggal_masuk: '' }),
            onFinish: () => setMemproses(false),
        });
    };

    const bukaPulang = (baris: AdmisiBaris) => {
        setTargetPulang(baris);
        setPulang({ cara_keluar: props.caraKeluar[0]?.value ?? '', kondisi_keluar: '', tanggal_keluar: '' });
        setGalatPulang({});
    };

    const kirimPulang = () => {
        if (!targetPulang) return;
        const data: { cara_keluar: string; kondisi_keluar?: string; tanggal_keluar?: string } = {
            cara_keluar: pulang.cara_keluar,
            kondisi_keluar: pulang.kondisi_keluar.trim() ? pulang.kondisi_keluar.trim() : undefined,
            tanggal_keluar: pulang.tanggal_keluar ? new Date(pulang.tanggal_keluar).toISOString() : undefined,
        };
        setMemprosesPulang(true);
        setGalatPulang({});
        router.post(`/rawat-inap/admisi/${targetPulang.id}/pulang`, data, {
            preserveScroll: true,
            onError: (e) => setGalatPulang(e),
            onSuccess: () => setTargetPulang(null),
            onFinish: () => setMemprosesPulang(false),
        });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{t('admisi', 'Admisi')}</h1>

            {bolehAdmisi ? (
                <section className={`${wadahTabel} mt-4`}>
                    <h2 className="border-b border-stone-100 px-4 py-3 text-sm font-semibold dark:border-stone-800">
                        {t('admisiBaru', 'Admisi Baru')}
                    </h2>
                    <form
                        className="grid gap-4 px-4 py-4 sm:grid-cols-2 lg:grid-cols-3"
                        onSubmit={(e) => {
                            e.preventDefault();
                            kirimAdmisi();
                        }}
                    >
                        <Field label={s.pendaftaran} error={galatTampil.pendaftaran_id}>
                            <select
                                required
                                value={form.pendaftaran_id}
                                onChange={(e) => setForm({ ...form, pendaftaran_id: e.target.value })}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {props.kunjungans.map((k) => (
                                    <option key={k.id} value={k.id}>
                                        {k.nomor_register ?? `#${k.id}`}
                                        {k.pasien ? ` — ${k.pasien.nama} (${k.pasien.no_rm})` : ''}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.tempatTidur} error={galatTampil.tempat_tidur_id}>
                            <select
                                required
                                value={form.tempat_tidur_id}
                                onChange={(e) => setForm({ ...form, tempat_tidur_id: e.target.value })}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {props.kosong.map((k) => (
                                    <option key={k.id} value={k.id}>
                                        {k.nama_ruangan} · {k.nama_kamar} · {k.nama_tempat_tidur} ({s.kelas} {k.kelas})
                                    </option>
                                ))}
                            </select>
                        </Field>
                        {adaDokter ? (
                            <Field label={s.dokter} error={galatTampil.dokter_id}>
                                <select
                                    value={form.dokter_id}
                                    onChange={(e) => setForm({ ...form, dokter_id: e.target.value })}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {(props.dokters ?? []).map((d) => (
                                        <option key={d.id} value={d.id}>
                                            {d.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        ) : null}
                        <Field label={s.kelas} error={galatTampil.kelas}>
                            <select
                                value={form.kelas}
                                onChange={(e) => setForm({ ...form, kelas: e.target.value })}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {[1, 2, 3, 4, 5, 6].map((n) => (
                                    <option key={n} value={n}>
                                        {n}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={t('tanggalMasuk', 'Tanggal Masuk')} error={galatTampil.tanggal_masuk}>
                            <input
                                type="datetime-local"
                                value={form.tanggal_masuk}
                                onChange={(e) => setForm({ ...form, tanggal_masuk: e.target.value })}
                                className={inputCls}
                            />
                        </Field>
                        <div className="flex items-end">
                            <button
                                type="submit"
                                className={btnPrimary}
                                disabled={memproses || !form.pendaftaran_id || !form.tempat_tidur_id}
                            >
                                {memproses ? s.memproses : s.simpan}
                            </button>
                        </div>
                    </form>
                </section>
            ) : null}

            <section className={`${wadahTabel} mt-4`}>
                <h2 className="border-b border-stone-100 px-4 py-3 text-sm font-semibold dark:border-stone-800">
                    {t('sedangDirawat', 'Sedang Dirawat')} · {props.dirawat.length}
                </h2>
                <div className="overflow-x-auto">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[22%]" />
                            <col className="w-[20%]" />
                            <col className="w-[15%]" />
                            <col className="w-[8%]" />
                            <col className="w-[15%]" />
                            <col className="w-[10%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>
                                    {t('kamar', 'Kamar')} / {s.tempatTidur}
                                </th>
                                <th className={th}>{s.dokter}</th>
                                <th className={th}>{s.kelas}</th>
                                <th className={th}>{t('tanggalMasuk', 'Tanggal Masuk')}</th>
                                <th className={th}>{s.status}</th>
                                <th className={`${th} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.dirawat.map((b) => (
                                <tr
                                    key={b.id}
                                    className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className={`${td} break-words`}>
                                        <span className="font-medium">{b.pasien?.nama ?? '—'}</span>
                                        {b.pasien ? (
                                            <span className="block text-xs text-stone-500">{b.pasien.no_rm}</span>
                                        ) : null}
                                    </td>
                                    <td className={`${td} break-words`}>{b.tempatTidur?.nama_tempat_tidur ?? '—'}</td>
                                    <td className={`${td} break-words`}>{b.dokter?.nama ?? '—'}</td>
                                    <td className={td}>{b.kelas ?? '—'}</td>
                                    <td className={`${td} whitespace-nowrap`}>{tampilTanggal(b.tanggal_masuk)}</td>
                                    <td className={td}>
                                        <span className="inline-flex rounded-full bg-sky-50 px-2 py-0.5 text-[11px] font-medium whitespace-nowrap text-sky-700 dark:bg-sky-900/40 dark:text-sky-200">
                                            {t('sedangDirawat', 'Sedang Dirawat')}
                                        </span>
                                    </td>
                                    <td className={td}>
                                        {bolehAdmisi ? (
                                            <div className="flex justify-end">
                                                <button
                                                    type="button"
                                                    className={kelasAksiKecil}
                                                    onClick={() => bukaPulang(b)}
                                                >
                                                    <i className="fa-solid fa-right-from-bracket" aria-hidden="true" />
                                                    {t('pulangkan', 'Pulangkan')}
                                                </button>
                                            </div>
                                        ) : (
                                            '—'
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {props.dirawat.length === 0 ? (
                                <tr>
                                    <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
            </section>

            <section className={`${wadahTabel} mt-4`}>
                <h2 className="border-b border-stone-100 px-4 py-3 text-sm font-semibold dark:border-stone-800">
                    {t('riwayatPulang', 'Riwayat Pulang')} · {props.riwayat.length}
                </h2>
                <div className="overflow-x-auto">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[20%]" />
                            <col className="w-[16%]" />
                            <col className="w-[7%]" />
                            <col className="w-[14%]" />
                            <col className="w-[14%]" />
                            <col className="w-[18%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>{s.tempatTidur}</th>
                                <th className={th}>{s.kelas}</th>
                                <th className={th}>{t('tanggalMasuk', 'Tanggal Masuk')}</th>
                                <th className={th}>{t('tanggalKeluar', 'Tanggal Keluar')}</th>
                                <th className={th}>{t('caraKeluar', 'Cara Keluar')}</th>
                                <th className={`${th} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.riwayat.map((b) => (
                                <tr
                                    key={b.id}
                                    className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className={`${td} break-words`}>
                                        <span className="font-medium">{b.pasien?.nama ?? '—'}</span>
                                        {b.pasien ? (
                                            <span className="block text-xs text-stone-500">{b.pasien.no_rm}</span>
                                        ) : null}
                                    </td>
                                    <td className={`${td} break-words`}>{b.tempatTidur?.nama_tempat_tidur ?? '—'}</td>
                                    <td className={td}>{b.kelas ?? '—'}</td>
                                    <td className={`${td} whitespace-nowrap`}>{tampilTanggal(b.tanggal_masuk)}</td>
                                    <td className={`${td} whitespace-nowrap`}>{tampilTanggal(b.tanggal_keluar)}</td>
                                    <td className={`${td} break-words`}>
                                        {labelCara(b.cara_keluar)}
                                        {b.kondisi_keluar ? (
                                            <span className="block text-xs text-stone-500">{b.kondisi_keluar}</span>
                                        ) : null}
                                    </td>
                                    <td className={td}>
                                        {bolehAdmisi ? (
                                            <div className="flex justify-end">
                                                <button
                                                    type="button"
                                                    className={kelasAksiKecil}
                                                    onClick={() =>
                                                        router.post(
                                                            `/rawat-inap/admisi/${b.id}/batal-pulang`,
                                                            {},
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                >
                                                    <i className="fa-solid fa-rotate-left" aria-hidden="true" />
                                                    {t('batalPulang', 'Batal Pulang')}
                                                </button>
                                            </div>
                                        ) : (
                                            '—'
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {props.riwayat.length === 0 ? (
                                <tr>
                                    <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
            </section>

            {targetPulang ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setTargetPulang(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={t('pulangkan', 'Pulangkan')}
                        className="w-full max-w-md overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h3 className="font-semibold">
                                {t('pulangkan', 'Pulangkan')} — {targetPulang.pasien?.nama ?? ''}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setTargetPulang(null)}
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
                                kirimPulang();
                            }}
                        >
                            <Field label={t('caraKeluar', 'Cara Keluar')} error={galatPulang.cara_keluar}>
                                <select
                                    required
                                    value={pulang.cara_keluar}
                                    onChange={(e) => setPulang({ ...pulang, cara_keluar: e.target.value })}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {props.caraKeluar.map((c) => (
                                        <option key={c.value} value={c.value}>
                                            {c.label}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={t('kondisiKeluar', 'Kondisi Keluar')} error={galatPulang.kondisi_keluar}>
                                <input
                                    value={pulang.kondisi_keluar}
                                    onChange={(e) => setPulang({ ...pulang, kondisi_keluar: e.target.value })}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={t('tanggalKeluar', 'Tanggal Keluar')} error={galatPulang.tanggal_keluar}>
                                <input
                                    type="datetime-local"
                                    value={pulang.tanggal_keluar}
                                    onChange={(e) => setPulang({ ...pulang, tanggal_keluar: e.target.value })}
                                    className={inputCls}
                                />
                            </Field>
                            <div className="flex items-center justify-end gap-2">
                                <button type="button" className={btnSecondary} onClick={() => setTargetPulang(null)}>
                                    {s.batal}
                                </button>
                                <button type="submit" className={btnPrimary} disabled={memprosesPulang}>
                                    {memprosesPulang ? s.memproses : t('pulangkan', 'Pulangkan')}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}

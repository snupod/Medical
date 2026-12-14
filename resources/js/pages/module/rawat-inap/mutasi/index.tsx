import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { isi, kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface KamarOpsi {
    id: number;
    nama_kamar: string;
    kelas: number;
}

interface MutasiBaris {
    id: number;
    pendaftaran_id: number | null;
    pasien_id: number | null;
    kamar_asal: string | null;
    kamar_tujuan: string | null;
    kelas_asal: string | null;
    kelas_tujuan: string | null;
    tanggal: string;
    alasan: string | null;
    kamarAsal: { id: number; nama_kamar: string } | null;
    kamarTujuan: { id: number; nama_kamar: string } | null;
}

interface Props {
    daftar: Paged<MutasiBaris>;
    kamars: KamarOpsi[];
    /** Opsional: halaman_mutasi saat ini tidak menyediakan daftar ini. */
    pendaftarans?: { id: number; nomor_register: string | null; pasien?: { nama: string; no_rm: string } | null }[];
    pasiens?: { id: number; nama: string; no_rm: string }[];
}

const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
const td = 'px-3 py-3';
const wadahTabel =
    'overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900';

export default function Mutasi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const t = (kunci: string, cadangan: string) => (s as unknown as Record<string, string>)[kunci] ?? cadangan;
    const bolehMutasi = page.props.auth.permissions.includes('rawat_inap.mutasi');
    const adaPendaftaran = (props.pendaftarans?.length ?? 0) > 0;
    const adaPasien = (props.pasiens?.length ?? 0) > 0;

    const [form, setForm] = useState({
        pendaftaran_id: '',
        pasien_id: '',
        kamar_asal_id: '',
        kamar_tujuan_id: '',
        kelas_asal: '',
        kelas_tujuan: '',
        tanggal: '',
        alasan: '',
    });
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [memproses, setMemproses] = useState(false);
    const galatTampil: Record<string, string> = { ...page.props.errors, ...galat };

    const kirim = () => {
        const data: {
            tanggal: string;
            pendaftaran_id?: number;
            pasien_id?: number;
            kamar_asal_id?: number;
            kamar_tujuan_id?: number;
            kelas_asal?: string;
            kelas_tujuan?: string;
            alasan?: string;
        } = { tanggal: form.tanggal };
        if (adaPendaftaran && form.pendaftaran_id) data.pendaftaran_id = Number(form.pendaftaran_id);
        if (adaPasien && form.pasien_id) data.pasien_id = Number(form.pasien_id);
        if (form.kamar_asal_id) data.kamar_asal_id = Number(form.kamar_asal_id);
        if (form.kamar_tujuan_id) data.kamar_tujuan_id = Number(form.kamar_tujuan_id);
        if (form.kelas_asal.trim()) data.kelas_asal = form.kelas_asal.trim();
        if (form.kelas_tujuan.trim()) data.kelas_tujuan = form.kelas_tujuan.trim();
        if (form.alasan.trim()) data.alasan = form.alasan.trim();
        setMemproses(true);
        setGalat({});
        router.post('/rawat-inap/mutasi', data, {
            preserveScroll: true,
            onError: (e) => setGalat(e),
            onSuccess: () =>
                setForm({
                    pendaftaran_id: '',
                    pasien_id: '',
                    kamar_asal_id: '',
                    kamar_tujuan_id: '',
                    kelas_asal: '',
                    kelas_tujuan: '',
                    tanggal: '',
                    alasan: '',
                }),
            onFinish: () => setMemproses(false),
        });
    };

    const opsiKamar = (k: KamarOpsi) => `${k.nama_kamar} (${s.kelas} ${k.kelas})`;

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{t('mutasiRuang', 'Mutasi Ruang')}</h1>
            <p className="mt-1 text-sm text-stone-500">{isi(s.jumlahData, { n: props.daftar.total })}</p>

            {bolehMutasi ? (
                <section className={`${wadahTabel} mt-4`}>
                    <h2 className="border-b border-stone-100 px-4 py-3 text-sm font-semibold dark:border-stone-800">
                        {t('catatMutasi', 'Catat Mutasi')}
                    </h2>
                    <form
                        className="grid gap-4 px-4 py-4 sm:grid-cols-2 lg:grid-cols-3"
                        onSubmit={(e) => {
                            e.preventDefault();
                            kirim();
                        }}
                    >
                        {adaPendaftaran ? (
                            <Field label={s.pendaftaran} error={galatTampil.pendaftaran_id}>
                                <select
                                    value={form.pendaftaran_id}
                                    onChange={(e) => setForm({ ...form, pendaftaran_id: e.target.value })}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {(props.pendaftarans ?? []).map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nomor_register ?? `#${p.id}`}
                                            {p.pasien ? ` — ${p.pasien.nama} (${p.pasien.no_rm})` : ''}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        ) : null}
                        {adaPasien ? (
                            <Field label={s.pasien} error={galatTampil.pasien_id}>
                                <select
                                    value={form.pasien_id}
                                    onChange={(e) => setForm({ ...form, pasien_id: e.target.value })}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {(props.pasiens ?? []).map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nama} ({p.no_rm})
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        ) : null}
                        <Field label={t('kamarAsal', 'Kamar Asal')} error={galatTampil.kamar_asal_id}>
                            <select
                                value={form.kamar_asal_id}
                                onChange={(e) => setForm({ ...form, kamar_asal_id: e.target.value })}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.kamars.map((k) => (
                                    <option key={k.id} value={k.id}>
                                        {opsiKamar(k)}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={t('kamarTujuan', 'Kamar Tujuan')} error={galatTampil.kamar_tujuan_id}>
                            <select
                                required
                                value={form.kamar_tujuan_id}
                                onChange={(e) => setForm({ ...form, kamar_tujuan_id: e.target.value })}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {props.kamars.map((k) => (
                                    <option key={k.id} value={k.id}>
                                        {opsiKamar(k)}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={t('kelasAsal', 'Kelas Asal')} error={galatTampil.kelas_asal}>
                            <input
                                value={form.kelas_asal}
                                onChange={(e) => setForm({ ...form, kelas_asal: e.target.value })}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={t('kelasTujuan', 'Kelas Tujuan')} error={galatTampil.kelas_tujuan}>
                            <input
                                value={form.kelas_tujuan}
                                onChange={(e) => setForm({ ...form, kelas_tujuan: e.target.value })}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.tanggal} error={galatTampil.tanggal}>
                            <input
                                type="date"
                                required
                                value={form.tanggal}
                                onChange={(e) => setForm({ ...form, tanggal: e.target.value })}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={t('alasan', 'Alasan')} error={galatTampil.alasan}>
                            <input
                                value={form.alasan}
                                onChange={(e) => setForm({ ...form, alasan: e.target.value })}
                                className={inputCls}
                            />
                        </Field>
                        <div className="flex items-end">
                            <button type="submit" className={btnPrimary} disabled={memproses}>
                                {memproses ? s.memproses : s.simpan}
                            </button>
                        </div>
                    </form>
                </section>
            ) : null}

            <section className={`${wadahTabel} mt-4`}>
                <div className="overflow-x-auto">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[13%]" />
                            <col className="w-[19%]" />
                            <col className="w-[10%]" />
                            <col className="w-[19%]" />
                            <col className="w-[10%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.tanggal}</th>
                                <th className={th}>{t('kamarAsal', 'Kamar Asal')}</th>
                                <th className={th}>{t('kelasAsal', 'Kelas Asal')}</th>
                                <th className={th}>{t('kamarTujuan', 'Kamar Tujuan')}</th>
                                <th className={th}>{t('kelasTujuan', 'Kelas Tujuan')}</th>
                                <th className={th}>{t('alasan', 'Alasan')}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.daftar.data.map((b) => (
                                <tr
                                    key={b.id}
                                    className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className={`${td} whitespace-nowrap`}>{b.tanggal}</td>
                                    <td className={`${td} break-words`}>
                                        {b.kamarAsal?.nama_kamar ?? b.kamar_asal ?? '—'}
                                    </td>
                                    <td className={td}>{b.kelas_asal ?? '—'}</td>
                                    <td className={`${td} break-words`}>
                                        {b.kamarTujuan?.nama_kamar ?? b.kamar_tujuan ?? '—'}
                                    </td>
                                    <td className={td}>{b.kelas_tujuan ?? '—'}</td>
                                    <td className={`${td} break-words`}>{b.alasan ?? '—'}</td>
                                </tr>
                            ))}
                            {props.daftar.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {isi(s.halamanDari, {
                            a: props.daftar.current_page,
                            b: props.daftar.last_page,
                            n: props.daftar.total,
                        })}
                    </span>
                    <NomorHalaman
                        aktif={props.daftar.current_page}
                        total={props.daftar.last_page}
                        onPilih={(n) => router.get('/rawat-inap/mutasi', { page: n }, { preserveScroll: true })}
                    />
                </div>
            </section>
        </AppLayout>
    );
}

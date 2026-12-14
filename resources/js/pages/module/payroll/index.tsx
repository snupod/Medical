import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    NomorHalaman,
    ToastLokal,
} from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisPengguna {
    id: number;
    name: string;
}

interface BarisPeriode {
    id: number;
    periode: string;
}

interface BarisJabatan {
    id: number;
    nama: string;
}

interface BarisGaji {
    id: number;
    nomor: string;
    user: BarisPengguna | null;
    periode: BarisPeriode | null;
    jabatan: BarisJabatan | null;
    jumlah: number;
    tunjangan: number;
    potongan: number;
    pph21: number;
    jumlah_bersih: number;
}

interface BarisCuti {
    id: number;
    user: BarisPengguna | null;
    mulai: string;
    selesai: string;
    jenis: string;
    status: string;
}

interface Props {
    daftar: Paged<BarisGaji>;
    periodes: BarisPeriode[];
    jabatans: BarisJabatan[];
    pegawais: BarisPengguna[];
    absensiHariIni: { id: number; jam_masuk: string | null; jam_keluar: string | null; status: string } | null;
    cutis: BarisCuti[];
}

const STATUS_PTKP = ['TK/0', 'TK/1', 'TK/2', 'TK/3', 'K/0', 'K/1', 'K/2', 'K/3'];

function rupiah(nilai: number, locale: string): string {
    return `Rp ${nilai.toLocaleString(locale, { maximumFractionDigits: 0 })}`;
}

export default function Payroll(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const locale = page.props.tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';
    const { daftar, periodes, jabatans, pegawais, absensiHariIni, cutis } = props;
    const bolehUbah = page.props.auth.permissions.includes('sdm.payroll');

    const [gajiTerbuka, setGajiTerbuka] = useState(false);
    const [cutiTerbuka, setCutiTerbuka] = useState(false);
    const [rekonUser, setRekonUser] = useState('');
    const [rekonTahun, setRekonTahun] = useState(String(new Date().getFullYear()));
    const [periodeTutup, setPeriodeTutup] = useState('');
    const [toastPeriode, setToastPeriode] = useState<{ pesan: string; kunci: number } | null>(null);

    const absen = (jenis: 'masuk' | 'keluar') =>
        router.post('/sdm/payroll/absensi', { jenis }, { preserveScroll: true });

    const verifikasiCuti = (id: number, status: 'disetujui' | 'ditolak') =>
        router.post(`/sdm/payroll/cuti/${id}/verifikasi`, { status }, { preserveScroll: true });

    const pegawai = () => (
        <>
            <option value="">{s.pilih}</option>
            {pegawais.map((p) => (
                <option key={p.id} value={p.id}>
                    {p.name}
                </option>
            ))}
        </>
    );

    const [gaji, setGaji] = useState({
        periode_id: '',
        user_id: '',
        jumlah: '0',
        tunjangan: '0',
        potongan: '0',
        iuran_pensiun: '0',
        jabatan_id: '',
        status_ptkp: 'TK/0',
        metode_pph: 'ter',
        npwp: true,
    });
    const [galatGaji, setGalatGaji] = useState<Record<string, string>>({});
    const [mengirimGaji, setMengirimGaji] = useState(false);

    const simpanGaji = () => {
        if (!gaji.periode_id || !gaji.user_id) return;
        setMengirimGaji(true);
        setGalatGaji({});
        router.post(
            '/sdm/payroll',
            {
                periode_id: Number(gaji.periode_id),
                user_id: Number(gaji.user_id),
                jumlah: Number(gaji.jumlah) || 0,
                tunjangan: Number(gaji.tunjangan) || 0,
                potongan: Number(gaji.potongan) || 0,
                jabatan_id: gaji.jabatan_id ? Number(gaji.jabatan_id) : null,
                status_ptkp: gaji.status_ptkp,
                iuran_pensiun: Number(gaji.iuran_pensiun) || 0,
                metode_pph: gaji.metode_pph,
                npwp: gaji.npwp,
            },
            {
                preserveScroll: true,
                onSuccess: () => setGajiTerbuka(false),
                onError: (e) => setGalatGaji(e),
                onFinish: () => setMengirimGaji(false),
            },
        );
    };

    const th = 'px-4 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div>
                <h1 className="mt-2 text-2xl font-bold">{s.payrollAbsensi}</h1>
                <p className="mt-1 text-sm text-stone-500">
                    {s.daftarGaji} · {s.jumlahData.replace('{n}', String(daftar.total))}
                </p>
            </div>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="text-sm font-semibold">{s.absensiHariIni}</h2>
                <p className="mt-1 text-sm text-stone-600 dark:text-stone-300">
                    {absensiHariIni
                        ? `${s.jamMasuk} ${absensiHariIni.jam_masuk?.slice(0, 5) ?? '—'} — ${s.jamKeluar} ${absensiHariIni.jam_keluar?.slice(0, 5) ?? '—'} (${absensiHariIni.status})`
                        : s.belumAbsen}
                </p>
                {bolehUbah ? (
                    <div className="mt-2 flex gap-2">
                        <button type="button" className={btnSecondary} onClick={() => absen('masuk')}>
                            <i className="fa-solid fa-right-to-bracket" aria-hidden="true" />
                            {s.absenMasuk}
                        </button>
                        <button type="button" className={btnSecondary} onClick={() => absen('keluar')}>
                            <i className="fa-solid fa-right-from-bracket" aria-hidden="true" />
                            {s.absenKeluar}
                        </button>
                    </div>
                ) : null}
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">{s.daftarGaji}</h2>
                    {bolehUbah ? (
                        <button type="button" className={btnPrimary} onClick={() => setGajiTerbuka(true)}>
                            <i className="fa-solid fa-plus" aria-hidden="true" />
                            {s.tambahPegajian}
                        </button>
                    ) : null}
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.nomor}</th>
                            <th className={th}>{s.pegawai}</th>
                            <th className={th}>{s.periode}</th>
                            <th className={th}>{s.jabatan}</th>
                            <th className={`${th} text-right`}>{s.jumlahGaji}</th>
                            <th className={`${th} text-right`}>{s.tunjangan}</th>
                            <th className={`${th} text-right`}>{s.potongan}</th>
                            <th className={`${th} text-right`}>{s.pph21}</th>
                            <th className={`${th} text-right`}>{s.gajiBersih}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {daftar.data.map((g) => (
                            <tr
                                key={g.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{g.nomor}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{g.user?.name ?? '—'}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{g.periode?.periode ?? '—'}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{g.jabatan?.nama ?? '—'}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">{rupiah(g.jumlah, locale)}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    {rupiah(g.tunjangan, locale)}
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">{rupiah(g.potongan, locale)}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">{rupiah(g.pph21, locale)}</td>
                                <td className="px-4 py-3 text-right font-medium whitespace-nowrap">
                                    {rupiah(g.jumlah_bersih, locale)}
                                </td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
                            <tr>
                                <td colSpan={9} className="px-4 py-10 text-center text-stone-500">
                                    <i
                                        className="fa-solid fa-money-bill-wave mb-3 block text-stone-300 text-4xl dark:text-stone-600"
                                        aria-hidden="true"
                                    />
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halamanDari
                            .replace('{a}', String(daftar.current_page))
                            .replace('{b}', String(daftar.last_page))
                            .replace('{n}', String(daftar.total))}
                    </span>
                    <NomorHalaman
                        aktif={daftar.current_page}
                        total={daftar.last_page}
                        onPilih={(n) => router.visit(`/sdm/payroll?page=${n}`, { preserveScroll: true })}
                    />
                </div>
            </section>

            <div className="mt-4 grid gap-4 xl:grid-cols-2">
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="text-sm font-semibold">{s.rekonsiliasi}</h2>
                    <div className="mt-3 flex flex-wrap items-end gap-3">
                        <Field label={s.pegawai}>
                            <select
                                value={rekonUser}
                                onChange={(e) => setRekonUser(e.target.value)}
                                aria-label={s.pegawai}
                                className={inputCls}
                            >
                                {pegawai()}
                            </select>
                        </Field>
                        <Field label={s.tahunPajak}>
                            <input
                                value={rekonTahun}
                                onChange={(e) => setRekonTahun(e.target.value)}
                                inputMode="numeric"
                                className={`${inputCls} w-28`}
                            />
                        </Field>
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={!rekonUser || !bolehUbah}
                            onClick={() =>
                                router.post(
                                    '/sdm/payroll/rekonsiliasi',
                                    { user_id: Number(rekonUser), tahun: Number(rekonTahun) },
                                    { preserveScroll: true },
                                )
                            }
                        >
                            {s.hitung}
                        </button>
                    </div>
                </section>

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <h2 className="text-sm font-semibold">{s.daftarCuti}</h2>
                        {bolehUbah ? (
                            <button type="button" className={btnPrimary} onClick={() => setCutiTerbuka(true)}>
                                <i className="fa-solid fa-plus" aria-hidden="true" />
                                {s.ajukanCuti}
                            </button>
                        ) : null}
                    </div>
                    <ul className="mt-3 divide-y divide-stone-100 dark:divide-stone-800">
                        {cutis.map((c) => (
                            <li key={c.id} className="flex flex-wrap items-center gap-2 py-2 text-sm">
                                <span className="font-medium">{c.user?.name ?? '—'}</span>
                                <span className="text-stone-500">
                                    {c.jenis} · {c.mulai} – {c.selesai}
                                </span>
                                <span
                                    className={`rounded-full px-2 py-0.5 text-xs font-medium ${
                                        c.status === 'disetujui'
                                            ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                            : c.status === 'ditolak'
                                              ? 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-200'
                                              : 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200'
                                    }`}
                                >
                                    {c.status}
                                </span>
                                {bolehUbah && c.status === 'menunggu' ? (
                                    <span className="ml-auto flex gap-2">
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => verifikasiCuti(c.id, 'disetujui')}
                                        >
                                            {s.setujui}
                                        </button>
                                        <button
                                            type="button"
                                            className="inline-flex items-center justify-center gap-2 rounded-md border border-red-300 bg-white px-4 py-2 text-sm font-medium text-red-700 shadow-sm hover:bg-red-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-red-900 dark:bg-stone-800 dark:hover:bg-red-950/40"
                                            onClick={() => verifikasiCuti(c.id, 'ditolak')}
                                        >
                                            {s.tolak}
                                        </button>
                                    </span>
                                ) : null}
                            </li>
                        ))}
                        {cutis.length === 0 ? <li className="py-3 text-sm text-stone-500">{s.belumAdaData}</li> : null}
                    </ul>
                </section>
            </div>

            {bolehUbah && periodes.length > 0 ? (
                <section className="mt-4 rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="text-sm font-semibold">{s.tutupPeriode}</h2>
                    <div className="mt-3 flex flex-wrap items-end gap-3">
                        <Field label={s.periode}>
                            <select
                                value={periodeTutup}
                                onChange={(e) => setPeriodeTutup(e.target.value)}
                                aria-label={s.periode}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {periodes.map((p) => (
                                    <option key={p.id} value={p.id}>
                                        {p.periode}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <button
                            type="button"
                            className={btnSecondary}
                            disabled={!periodeTutup}
                            onClick={() =>
                                router.post(
                                    `/sdm/payroll/${periodeTutup}/tutup`,
                                    {},
                                    {
                                        preserveScroll: true,
                                        onSuccess: () =>
                                            setToastPeriode({ pesan: s.periodeDitutup, kunci: Date.now() }),
                                    },
                                )
                            }
                        >
                            {s.tutupPeriode}
                        </button>
                    </div>
                </section>
            ) : null}
            {toastPeriode ? (
                <ToastLokal
                    pesan={toastPeriode.pesan}
                    jenis="sukses"
                    kunci={toastPeriode.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToastPeriode(null)}
                />
            ) : null}

            {gajiTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setGajiTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.tambahPegajian}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.tambahPegajian}</h2>
                            <button
                                type="button"
                                onClick={() => setGajiTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="flex min-h-0 flex-col">
                            <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                <Field label={s.periode} error={galatGaji.periode_id}>
                                    <select
                                        value={gaji.periode_id}
                                        onChange={(e) => setGaji((g) => ({ ...g, periode_id: e.target.value }))}
                                        required
                                        className={inputCls}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {periodes.map((p) => (
                                            <option key={p.id} value={p.id}>
                                                {p.periode}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={s.pegawai} error={galatGaji.user_id}>
                                    <select
                                        value={gaji.user_id}
                                        onChange={(e) => setGaji((g) => ({ ...g, user_id: e.target.value }))}
                                        required
                                        className={inputCls}
                                    >
                                        {pegawai()}
                                    </select>
                                </Field>
                                <Field label={`${s.jumlahGaji} *`} error={galatGaji.jumlah}>
                                    <input
                                        type="number"
                                        min={0}
                                        step="any"
                                        required
                                        value={gaji.jumlah}
                                        onChange={(e) => setGaji((g) => ({ ...g, jumlah: e.target.value }))}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.tunjangan} error={galatGaji.tunjangan}>
                                    <input
                                        type="number"
                                        min={0}
                                        step="any"
                                        value={gaji.tunjangan}
                                        onChange={(e) => setGaji((g) => ({ ...g, tunjangan: e.target.value }))}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.potongan} error={galatGaji.potongan}>
                                    <input
                                        type="number"
                                        min={0}
                                        step="any"
                                        value={gaji.potongan}
                                        onChange={(e) => setGaji((g) => ({ ...g, potongan: e.target.value }))}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.iuranPensiun} error={galatGaji.iuran_pensiun}>
                                    <input
                                        type="number"
                                        min={0}
                                        step="any"
                                        value={gaji.iuran_pensiun}
                                        onChange={(e) => setGaji((g) => ({ ...g, iuran_pensiun: e.target.value }))}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.jabatan} error={galatGaji.jabatan_id}>
                                    <select
                                        value={gaji.jabatan_id}
                                        onChange={(e) => setGaji((g) => ({ ...g, jabatan_id: e.target.value }))}
                                        className={inputCls}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {jabatans.map((j) => (
                                            <option key={j.id} value={j.id}>
                                                {j.nama}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={s.statusPtkp} error={galatGaji.status_ptkp}>
                                    <select
                                        value={gaji.status_ptkp}
                                        onChange={(e) => setGaji((g) => ({ ...g, status_ptkp: e.target.value }))}
                                        className={inputCls}
                                    >
                                        {STATUS_PTKP.map((st) => (
                                            <option key={st} value={st}>
                                                {st}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={s.metodePph} error={galatGaji.metode_pph}>
                                    <select
                                        value={gaji.metode_pph}
                                        onChange={(e) => setGaji((g) => ({ ...g, metode_pph: e.target.value }))}
                                        className={inputCls}
                                    >
                                        <option value="ter">TER</option>
                                        <option value="progresif">Progresif</option>
                                    </select>
                                </Field>
                                <label className="flex items-center gap-2 self-end pb-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                                    <input
                                        type="checkbox"
                                        checked={gaji.npwp}
                                        onChange={(e) => setGaji((g) => ({ ...g, npwp: e.target.checked }))}
                                        className="size-4 accent-teal-700"
                                    />
                                    {s.punyaNpwp}
                                </label>
                            </div>
                            <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                <button type="button" className={btnSecondary} onClick={() => setGajiTerbuka(false)}>
                                    {s.batal}
                                </button>
                                <button
                                    type="button"
                                    className={btnPrimary}
                                    onClick={simpanGaji}
                                    disabled={mengirimGaji}
                                >
                                    {mengirimGaji ? s.menyimpan : s.simpan}
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            ) : null}

            {cutiTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setCutiTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.ajukanCuti}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.ajukanCuti}</h2>
                            <button
                                type="button"
                                onClick={() => setCutiTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <Form
                            action="/sdm/payroll/cuti"
                            method="post"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setCutiTerbuka(false)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        <Field label={s.pegawai} error={errors.user_id}>
                                            <select name="user_id" required defaultValue="" className={inputCls}>
                                                {pegawai()}
                                            </select>
                                        </Field>
                                        <Field label={s.jenisCuti} error={errors.jenis}>
                                            <input
                                                name="jenis"
                                                required
                                                defaultValue="tahunan"
                                                maxLength={60}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={s.tanggalMulai} error={errors.mulai}>
                                            <input name="mulai" type="date" required className={inputCls} />
                                        </Field>
                                        <Field label={s.tanggalSelesai} error={errors.selesai}>
                                            <input name="selesai" type="date" required className={inputCls} />
                                        </Field>
                                        <div className="sm:col-span-2">
                                            <Field label={s.catatan} error={errors.catatan}>
                                                <textarea name="catatan" rows={2} className={inputCls} />
                                            </Field>
                                        </div>
                                    </div>
                                    <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => setCutiTerbuka(false)}
                                        >
                                            {s.batal}
                                        </button>
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.menyimpan : s.simpan}
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}

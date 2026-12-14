import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { GalatApi, kirimJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from '../../../../components/Controls';
import { PanelOperasi } from '../../../../components/PanelDomain';
import { kelasAksiKecil } from '../../../../components/Pelayanan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface PendaftaranPilihan {
    id: number;
    nomor_register: string;
    pasien: { id: number; nama: string; no_rm: string } | null;
}

interface OperasiBaris extends Record<string, unknown> {
    id: number;
}

interface Props {
    daftar: OperasiBaris[];
    pendaftarans: PendaftaranPilihan[];
}

function teks(v: unknown): string {
    if (v == null || v === '') return '—';
    if (typeof v === 'string' || typeof v === 'number' || typeof v === 'boolean') return String(v);
    if (typeof v === 'object') {
        const o = v as Record<string, unknown>;
        const nama = o['nama'] ?? o['name'];
        if (typeof nama === 'string' && nama) return nama;
        if (typeof o['id'] === 'number') return `#${o['id']}`;
    }
    return '—';
}

function tanggalTeks(v: unknown): string {
    return typeof v === 'string' && v ? v.replace('T', ' ').slice(0, 16) : teks(v);
}

const STATUS_TERJADWAL = ['terjadwal', 'dijadwalkan'];

export default function Operasi(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const izin = page.props.auth?.permissions ?? [];
    const bolehUbah = izin.includes('bedah.operasi_update');
    const bolehBatal = izin.includes('bedah.operasi_batal');

    const [pendaftaranId, setPendaftaranId] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [galat, setGalat] = useState('');
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);
    const [selesaiUntuk, setSelesaiUntuk] = useState<OperasiBaris | null>(null);
    const [waktuSelesai, setWaktuSelesai] = useState('');
    const [laporan, setLaporan] = useState('');
    const [batalUntuk, setBatalUntuk] = useState<OperasiBaris | null>(null);
    const [alasan, setAlasan] = useState('');

    const pendaftaranAngka = pendaftaranId ? Number(pendaftaranId) : null;

    const jalankan = async (url: string, badan: unknown, sesudah?: () => void) => {
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<{ message?: string }>(url, badan);
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            sesudah?.();
            router.reload();
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        } finally {
            setMengirim(false);
        }
    };

    const bukaSelesai = (baris: OperasiBaris) => {
        setSelesaiUntuk(baris);
        setWaktuSelesai('');
        setLaporan('');
        setGalat('');
    };

    const bukaBatal = (baris: OperasiBaris) => {
        setBatalUntuk(baris);
        setAlasan('');
        setGalat('');
    };

    const galatEl = galat ? (
        <p className="mt-3 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
            <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
            {galat}
        </p>
    ) : null;

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis="sukses"
                    kunci={toast.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}

            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-user-doctor text-teal-600" aria-hidden="true" />
                {s.panelOperasi}
            </h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <Field label={s.pendaftaran}>
                    <select
                        value={pendaftaranId}
                        onChange={(e) => setPendaftaranId(e.target.value)}
                        className={inputCls}
                    >
                        <option value="">{s.pilih}</option>
                        {props.pendaftarans.map((p) => (
                            <option key={p.id} value={p.id}>
                                {p.nomor_register} · {p.pasien?.nama ?? '—'} ({p.pasien?.no_rm ?? '—'})
                            </option>
                        ))}
                    </select>
                </Field>
            </section>

            <div className="mt-4">
                <PanelOperasi pendaftaranId={pendaftaranAngka} />
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">{s.panelOperasi}</h2>
                    {galatEl}
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[18%]" />
                        <col className="w-[12%]" />
                        <col className="w-[16%]" />
                        <col className="w-[12%]" />
                        <col className="w-[10%]" />
                        <col className="w-[18%]" />
                        <col className="w-[14%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.namaOperasi}</th>
                            <th className={th}>{s.golonganOperasi}</th>
                            <th className={th}>{s.tanggalMulai}</th>
                            <th className={th}>{s.status}</th>
                            <th className={th}>{s.operator}</th>
                            <th className={th}>{s.laporanOperasi}</th>
                            <th className={`${th} text-right`}>{s.aksi}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.daftar.map((o) => {
                            const status = teks(o['status']);
                            const terjadwal = STATUS_TERJADWAL.includes(status);
                            const dalamProses = status === 'dalam_proses';
                            const kelasStatus =
                                status === 'selesai'
                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                    : status === 'batal'
                                      ? 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-200'
                                      : dalamProses
                                        ? 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200'
                                        : 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200';
                            return (
                                <tr
                                    key={o.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 font-medium break-words">{teks(o['nama_operasi'])}</td>
                                    <td className="px-3 py-3 break-words">{teks(o['golongan_operasi'])}</td>
                                    <td className="px-3 py-3 whitespace-nowrap">{tanggalTeks(o['tanggal_mulai'])}</td>
                                    <td className="px-3 py-3">
                                        <span
                                            className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap ${kelasStatus}`}
                                        >
                                            {status}
                                        </span>
                                    </td>
                                    <td className="px-3 py-3 break-words">{teks(o['operator'])}</td>
                                    <td className="px-3 py-3 text-xs break-words">{teks(o['laporan_operasi'])}</td>
                                    <td className="px-3 py-3">
                                        <div className="flex flex-wrap items-center justify-end gap-1.5">
                                            {bolehUbah && terjadwal ? (
                                                <button
                                                    type="button"
                                                    className={kelasAksiKecil}
                                                    disabled={mengirim}
                                                    onClick={() =>
                                                        void jalankan(`/pelayanan/operasi/${o.id}/mulai`, {})
                                                    }
                                                >
                                                    {s.mulai}
                                                </button>
                                            ) : null}
                                            {bolehUbah && dalamProses ? (
                                                <button
                                                    type="button"
                                                    className={kelasAksiKecil}
                                                    disabled={mengirim}
                                                    onClick={() => bukaSelesai(o)}
                                                >
                                                    {s.selesai}
                                                </button>
                                            ) : null}
                                            {bolehBatal && (terjadwal || dalamProses) ? (
                                                <button
                                                    type="button"
                                                    className={kelasAksiKecil}
                                                    disabled={mengirim}
                                                    onClick={() => bukaBatal(o)}
                                                >
                                                    {s.batal}
                                                </button>
                                            ) : null}
                                            {!bolehUbah && !bolehBatal ? '—' : null}
                                        </div>
                                    </td>
                                </tr>
                            );
                        })}
                        {props.daftar.length === 0 ? (
                            <tr>
                                <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {selesaiUntuk ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setSelesaiUntuk(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.selesai}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.selesai} — {teks(selesaiUntuk['nama_operasi'])}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setSelesaiUntuk(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="grid gap-4 overflow-y-auto px-5 py-4">
                            <Field label={s.waktuSelesai}>
                                <input
                                    type="datetime-local"
                                    value={waktuSelesai}
                                    onChange={(e) => setWaktuSelesai(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.laporanOperasi}>
                                <textarea
                                    value={laporan}
                                    onChange={(e) => setLaporan(e.target.value)}
                                    rows={4}
                                    className={inputCls}
                                />
                            </Field>
                            {galatEl}
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setSelesaiUntuk(null)}>
                                {s.batal}
                            </button>
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={mengirim || !waktuSelesai || !laporan.trim()}
                                onClick={() =>
                                    void jalankan(
                                        `/pelayanan/operasi/${selesaiUntuk.id}/selesai`,
                                        { waktu_selesai: waktuSelesai, laporan_operasi: laporan },
                                        () => setSelesaiUntuk(null),
                                    )
                                }
                            >
                                {mengirim ? s.menyimpan : s.selesai}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}

            {batalUntuk ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setBatalUntuk(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.alasanPembatalan}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-md flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.batal} — {teks(batalUntuk['nama_operasi'])}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setBatalUntuk(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="grid gap-4 overflow-y-auto px-5 py-4">
                            <Field label={s.alasanPembatalan}>
                                <input
                                    value={alasan}
                                    onChange={(e) => setAlasan(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            {galatEl}
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setBatalUntuk(null)}>
                                {s.tutup}
                            </button>
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={mengirim || !alasan.trim()}
                                onClick={() =>
                                    void jalankan(`/pelayanan/operasi/${batalUntuk.id}/batal`, { alasan }, () =>
                                        setBatalUntuk(null),
                                    )
                                }
                            >
                                {mengirim ? s.menyimpan : s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}

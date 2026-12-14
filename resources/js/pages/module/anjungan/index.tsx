import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, Field, Flash, inputCls, ModalHapus } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface PoliPilihan {
    id: number;
    nama: string;
    kode: string;
}

interface BarisAksi {
    id: number;
    kode_panggil: string;
    no_rm: string | null;
    nama_pasien: string | null;
    jenis: string;
    status: string;
    antrian: string | null;
    tanggal: string;
    waktu_dipanggil: string | null;
    poli: PoliPilihan | null;
}

interface Props {
    daftar: BarisAksi[];
    polis: PoliPilihan[];
}

export default function Anjungan({ daftar, polis }: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [noRm, setNoRm] = useState('');
    const [berikutnyaJenis, setBerikutnyaJenis] = useState('poli');
    const [berikutnyaPoli, setBerikutnyaPoli] = useState('');
    const [batalId, setBatalId] = useState<number | null>(null);

    const formCheckin = useForm({ no_rm: '', jenis: 'poli', poli_id: '' as string });

    const labelJenis = (j: string) =>
        j === 'apotek' ? s.apotek : j === 'lab' ? s.laboratorium : j === 'poli' ? s.poli : s.loket;

    const kelasStatus = (status: string) =>
        status === 'dipanggil'
            ? 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
            : status === 'selesai'
              ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
              : status === 'batal'
                ? 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'
                : 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200';

    const checkin = () => {
        formCheckin.transform((d) => ({
            ...d,
            poli_id: d.poli_id === '' ? undefined : Number(d.poli_id),
        }));
        formCheckin.post('/anjungan/checkin', { preserveScroll: true });
    };

    const berikutnya = () => {
        router.post(
            '/anjungan/berikutnya',
            {
                jenis: berikutnyaJenis,
                poli_id: berikutnyaPoli === '' ? undefined : Number(berikutnyaPoli),
            },
            { preserveScroll: true },
        );
    };

    const aksi = (id: number, aksiNama: string) => {
        router.post(`/anjungan/${id}/${aksiNama}`, {}, { preserveScroll: true });
    };

    const tombolAksi =
        'inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-md px-2.5 py-1.5 text-xs font-medium shadow-sm transition-colors';

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-ticket text-teal-600" aria-hidden="true" />
                Anjungan
            </h1>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-3">
                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-right-to-bracket text-teal-600" aria-hidden="true" />
                        {s.checkin}
                    </h2>
                    <div className="mt-4 space-y-4">
                        <Field label={s.nomorRm} error={formCheckin.errors.no_rm}>
                            <input
                                value={noRm}
                                onChange={(e) => {
                                    setNoRm(e.target.value);
                                    formCheckin.setData('no_rm', e.target.value);
                                }}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.jenis}>
                            <select
                                value={formCheckin.data.jenis}
                                onChange={(e) => formCheckin.setData('jenis', e.target.value)}
                                className={inputCls}
                            >
                                <option value="poli">{s.poli}</option>
                                <option value="apotek">{s.apotek}</option>
                                <option value="lab">{s.laboratorium}</option>
                                <option value="loket">{s.loket}</option>
                            </select>
                        </Field>
                        <Field label={s.poli} error={formCheckin.errors.poli_id}>
                            <select
                                value={formCheckin.data.poli_id}
                                onChange={(e) => formCheckin.setData('poli_id', e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {polis.map((p) => (
                                    <option key={p.id} value={p.id}>
                                        {p.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formCheckin.processing || !noRm.trim()}
                            onClick={checkin}
                        >
                            {formCheckin.processing ? s.menyimpan : s.checkin}
                        </button>
                    </div>
                </section>

                {/* formCheckin.poli_id diselaraskan dari select di atas sebelum kirim */}
                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-bullhorn text-teal-600" aria-hidden="true" />
                        {s.berikutnya}
                    </h2>
                    <div className="mt-4 space-y-4">
                        <Field label={s.jenis}>
                            <select
                                value={berikutnyaJenis}
                                onChange={(e) => setBerikutnyaJenis(e.target.value)}
                                className={inputCls}
                            >
                                <option value="poli">{s.poli}</option>
                                <option value="apotek">{s.apotek}</option>
                                <option value="lab">{s.laboratorium}</option>
                                <option value="loket">{s.loket}</option>
                            </select>
                        </Field>
                        <Field label={s.poli}>
                            <select
                                value={berikutnyaPoli}
                                onChange={(e) => setBerikutnyaPoli(e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {polis.map((p) => (
                                    <option key={p.id} value={p.id}>
                                        {p.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button type="button" className={btnPrimary} onClick={berikutnya}>
                            <i className="fa-solid fa-forward" aria-hidden="true" />
                            {s.berikutnya}
                        </button>
                    </div>
                </section>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kodePanggil}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.pasien}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenis}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.poli}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {daftar.map((a) => (
                            <tr key={a.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3">
                                    <span className="inline-flex items-center justify-center rounded-md bg-gradient-to-r from-teal-600 to-cyan-600 px-2 py-1 font-mono text-xs font-bold text-white shadow-sm">
                                        {a.kode_panggil}
                                    </span>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <p className="font-medium">{a.nama_pasien ?? '—'}</p>
                                    <p className="font-mono text-xs text-stone-500">{a.no_rm ?? ''}</p>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{labelJenis(a.jenis)}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{a.poli?.nama ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center rounded-full px-2.5 py-1 text-xs font-medium ${kelasStatus(a.status)}`}
                                    >
                                        {a.status}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        {a.status === 'menunggu' ? (
                                            <button
                                                type="button"
                                                className={`${tombolAksi} bg-teal-600 text-white hover:bg-teal-700`}
                                                onClick={() => aksi(a.id, 'panggil')}
                                            >
                                                <i className="fa-solid fa-bullhorn" aria-hidden="true" />
                                                {s.panggil}
                                            </button>
                                        ) : null}
                                        {a.status === 'dipanggil' ? (
                                            <button
                                                type="button"
                                                className={`${tombolAksi} bg-emerald-600 text-white hover:bg-emerald-700`}
                                                onClick={() => aksi(a.id, 'selesai')}
                                            >
                                                <i className="fa-solid fa-check" aria-hidden="true" />
                                                {s.selesai}
                                            </button>
                                        ) : null}
                                        {a.status !== 'batal' && a.status !== 'selesai' ? (
                                            <button
                                                type="button"
                                                title={s.batalkan}
                                                aria-label={s.batalkan}
                                                className={`${tombolAksi} border border-red-200 bg-red-50 text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300`}
                                                onClick={() => setBatalId(a.id)}
                                            >
                                                <i className="fa-solid fa-ban" aria-hidden="true" />
                                            </button>
                                        ) : null}
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {daftar.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            <ModalHapus
                terbuka={batalId !== null}
                judul={s.batalkan}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.batalkan}
                onBatal={() => setBatalId(null)}
                onYa={() => {
                    if (batalId !== null) aksi(batalId, 'batal');
                    setBatalId(null);
                }}
            />
        </AppLayout>
    );
}

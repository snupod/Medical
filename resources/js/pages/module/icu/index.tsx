import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface BarisRuang {
    id: number;
    jenis: string;
    nama_ruang: string;
    kapasitas: number;
    terisi: number;
}

interface BarisIcu {
    id: number;
    layanan_id: number | null;
    layanan: BarisRuang | null;
    pasien_id: number;
    nama_pasien: string | null;
    no_rm: string | null;
    tanggal: string;
    ventilator: boolean;
    skor: number;
    kategori: string;
    catatan: string | null;
}

interface PasienOpsi {
    id: number;
    nama: string;
    no_rm: string;
}

interface Props {
    daftar: BarisIcu[];
    ruangs: BarisRuang[];
    pasiens?: PasienOpsi[];
}

export default function Icu(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehKelola = page.props.auth.permissions.includes('layanan_khusus.kelola');
    const adaPasien = (props.pasiens?.length ?? 0) > 0;

    const [pasienId, setPasienId] = useState('');
    const [layananId, setLayananId] = useState('');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [ventilator, setVentilator] = useState(false);
    const [skor, setSkor] = useState('');
    const [catatan, setCatatan] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const simpan = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/icu',
            {
                layanan_id: layananId ? Number(layananId) : null,
                pasien_id: pasienId === '' ? null : Number(pasienId),
                tanggal,
                ventilator,
                skor: skor === '' ? null : Number(skor),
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
                    <h1 className="mt-2 text-2xl font-bold">{s.penilaianIcu}</h1>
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
                        <Field label={s.ruang} error={galat.layanan_id}>
                            <select
                                value={layananId}
                                onChange={(e) => setLayananId(e.target.value)}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {props.ruangs.map((r) => (
                                    <option key={r.id} value={r.id}>
                                        {r.nama_ruang} ({r.jenis})
                                    </option>
                                ))}
                            </select>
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
                        <Field label={s.skor} error={galat.skor}>
                            <input
                                type="number"
                                min={0}
                                max={100}
                                required
                                value={skor}
                                onChange={(e) => setSkor(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.ventilator} error={galat.ventilator}>
                            <span className="flex h-[42px] items-center">
                                <input
                                    type="checkbox"
                                    checked={ventilator}
                                    onChange={(e) => setVentilator(e.target.checked)}
                                    className="size-4"
                                />
                            </span>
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
                    {bolehKelola ? (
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
                            <col className="w-[16%]" />
                            <col className="w-[8%]" />
                            <col className="w-[12%]" />
                            <col className="w-[12%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.tanggal}</th>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>{s.ruang}</th>
                                <th className={th}>{s.skor}</th>
                                <th className={th}>{s.kategori}</th>
                                <th className={th}>{s.ventilator}</th>
                                <th className={th}>{s.catatan}</th>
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
                                    <td className="px-3 py-3 break-words">{d.layanan?.nama_ruang ?? '—'}</td>
                                    <td className="px-3 py-3">{d.skor}</td>
                                    <td className="px-3 py-3 break-words">{d.kategori}</td>
                                    <td className="px-3 py-3">{d.ventilator ? s.ya : s.tidakPunya}</td>
                                    <td className="px-3 py-3 break-words text-stone-600 dark:text-stone-300">
                                        {d.catatan || '—'}
                                    </td>
                                </tr>
                            ))}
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
            </div>
        </AppLayout>
    );
}

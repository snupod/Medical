import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface Opname {
    id: number;
    ruang: string;
    catatan: string | null;
    status: string | null;
    created_at: string | null;
}

interface RuanganOpsi {
    id: number;
    kode: string;
    nama: string;
}

interface Props {
    daftar: Paged<Opname>;
    filters: { ruang: string };
    ruangans: RuanganOpsi[];
}

export default function OpnamePage(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.daftar;

    const [ruangId, setRuangId] = useState('');
    const [ruangTeks, setRuangTeks] = useState('');
    const [catatan, setCatatan] = useState('');

    const form = useForm({ ruang_id: '', ruang: '', catatan: '' });

    const buat = () => {
        const ruangan = props.ruangans.find((r) => String(r.id) === ruangId);
        form.setData({
            ruang_id: ruangId,
            ruang: ruangan ? ruangan.nama : ruangTeks,
            catatan,
        });
        form.transform((d) => ({
            ...d,
            ruang_id: d.ruang_id === '' ? undefined : Number(d.ruang_id),
            catatan: d.catatan || undefined,
        }));
        form.post('/gudang/opname', { preserveScroll: true });
    };

    const bukaHalaman = (halaman: number) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (props.filters.ruang) kueri.ruang = props.filters.ruang;
        router.get('/gudang/opname', kueri, { preserveScroll: true, preserveState: true });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-clipboard-check text-teal-600" aria-hidden="true" />
                {s.stokOpname}
            </h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="font-semibold">{s.buatOpname}</h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-3">
                    <Field label={s.ruangan} error={form.errors.ruang_id}>
                        <select value={ruangId} onChange={(e) => setRuangId(e.target.value)} className={inputCls}>
                            <option value="">—</option>
                            {props.ruangans.map((r) => (
                                <option key={r.id} value={r.id}>
                                    {r.kode} · {r.nama}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.ruangan} error={form.errors.ruang}>
                        <input
                            value={ruangTeks}
                            onChange={(e) => setRuangTeks(e.target.value)}
                            placeholder={s.ruangan}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.catatan} error={form.errors.catatan}>
                        <input value={catatan} onChange={(e) => setCatatan(e.target.value)} className={inputCls} />
                    </Field>
                </div>
                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={form.processing} onClick={buat}>
                        {form.processing ? s.menyimpan : s.buatOpname}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                ID
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.ruangan}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.catatan}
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
                        {daftar.data.map((o) => (
                            <tr key={o.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs">{o.id}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{o.ruang}</td>
                                <td className="px-4 py-3">{o.catatan ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">{o.status ?? '—'}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <Link
                                        href={`/gudang/opname/${o.id}`}
                                        className="inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-md border border-stone-300 bg-white px-2.5 py-1.5 text-xs font-medium text-stone-700 shadow-sm transition-colors hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                    >
                                        <i className="fa-solid fa-list-check" aria-hidden="true" />
                                        {s.detail}
                                    </Link>
                                </td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halaman} {daftar.current_page} {s.dari} {daftar.last_page}
                    </span>
                    <NomorHalaman aktif={daftar.current_page} total={daftar.last_page} onPilih={bukaHalaman} />
                </div>
            </section>
        </AppLayout>
    );
}

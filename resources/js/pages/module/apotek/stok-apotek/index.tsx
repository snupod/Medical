import { Form, usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../../components/Controls';
import { Panel, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisStok {
    id: number;
    kode_obat: string;
    nama_obat: string;
    qty: number;
    satuan: string;
    expired: string;
    user_input: string;
}

interface StokKlinik {
    kode_obat_alkes: string;
    nama_obat_alkes: string;
    total_stok: number;
    satuan: string | null;
    satuan_kecil: string | null;
    satuan_sedang: string | null;
}

interface Props {
    stok_apotek: BarisStok[];
    stok_obat_klinik: StokKlinik[];
}

export default function StokApotek(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehTambah = page.props.auth.permissions.includes('apotek.stok_create');

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.stokApotek}</h1>

            {bolehTambah ? (
                <div className="mt-4">
                    <Panel judul={s.tambahStokApotek}>
                        <Form action="/apotek/stok-apotek" method="post" className="px-4 py-4">
                            {({ errors, processing }) => (
                                <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-5">
                                    <Field label={s.kodeObatLabel} error={errors.kode_obat}>
                                        <input name="kode_obat" required className={inputCls} />
                                    </Field>
                                    <Field label={s.namaObat} error={errors.nama_obat}>
                                        <input name="nama_obat" required className={inputCls} />
                                    </Field>
                                    <Field label={s.qtyLabel} error={errors.qty}>
                                        <input name="qty" type="number" min={1} required className={inputCls} />
                                    </Field>
                                    <Field label={s.satuan} error={errors.satuan}>
                                        <input name="satuan" required className={inputCls} />
                                    </Field>
                                    <Field label={s.kadaluarsa} error={errors.expired}>
                                        <input name="expired" type="date" required className={inputCls} />
                                    </Field>
                                    <div className="sm:col-span-2 xl:col-span-5 flex justify-end">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.menyimpan : s.simpan}
                                        </button>
                                    </div>
                                </div>
                            )}
                        </Form>
                    </Panel>
                </div>
            ) : null}

            <div className="mt-4">
                <Panel judul={s.stokApotek}>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.namaObat}</th>
                                    <th className={`${thCls} text-right`}>{s.jumlah}</th>
                                    <th className={thCls}>{s.kadaluarsa}</th>
                                    <th className={thCls}>{s.petugas}</th>
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {props.stok_apotek.map((st) => (
                                    <tr
                                        key={st.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3">
                                            {st.nama_obat}
                                            <span className="block text-xs text-stone-500">{st.kode_obat}</span>
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {st.qty} {st.satuan}
                                        </td>
                                        <td className="px-3 py-3 whitespace-nowrap">{st.expired}</td>
                                        <td className="px-3 py-3">{st.user_input}</td>
                                    </tr>
                                ))}
                                {props.stok_apotek.length === 0 ? (
                                    <tr>
                                        <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>
            </div>

            <div className="mt-4">
                <Panel judul={s.stokObatKlinik}>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.namaObat}</th>
                                    <th className={`${thCls} text-right`}>{s.totalStokKlinik}</th>
                                    <th className={thCls}>{s.satuan}</th>
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {props.stok_obat_klinik.map((st) => (
                                    <tr
                                        key={st.kode_obat_alkes}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3">
                                            {st.nama_obat_alkes}
                                            <span className="block text-xs text-stone-500">{st.kode_obat_alkes}</span>
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">{st.total_stok}</td>
                                        <td className="px-3 py-3">{st.satuan_kecil ?? st.satuan ?? '—'}</td>
                                    </tr>
                                ))}
                                {props.stok_obat_klinik.length === 0 ? (
                                    <tr>
                                        <td colSpan={3} className="px-4 py-10 text-center text-stone-500">
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>
            </div>
        </AppLayout>
    );
}

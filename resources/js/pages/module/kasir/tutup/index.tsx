import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { angka, KartuAngka, Panel, rupiah, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Ringkasan {
    tanggal: string;
    jumlah_transaksi: number;
    total_tagihan: number;
    tunai: number;
    non_tunai: number;
}

interface Penutupan {
    id: number;
    tanggal: string;
    jumlah_transaksi: number;
    total_tagihan: unknown;
    tunai: unknown;
    non_tunai: unknown;
    kas_awal: unknown;
    kas_diharapkan: unknown;
    kas_aktual: unknown;
    selisih: unknown;
    catatan: string | null;
    ditutup_oleh: number | null;
    ditutup_pada: string | null;
}

interface BarisTutup extends Omit<Penutupan, 'ditutup_oleh'> {
    penutup: string | null;
}

interface Props {
    tanggal: string;
    ringkasan: Ringkasan;
    penutupan: Penutupan | null;
    riwayat: BarisTutup[];
}

export default function TutupKas(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { ringkasan, penutupan, riwayat } = props;
    const [tanggal, setTanggal] = useState(props.tanggal);

    const muatTanggal = (nilai: string) => {
        setTanggal(nilai);
        if (nilai) router.get('/kasir/tutup', { tanggal: nilai }, { preserveState: true, preserveScroll: true });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.tutupKas}</h1>
                    <p className="mt-1 text-sm text-stone-500">{ringkasan.tanggal}</p>
                </div>
                <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                    {s.tanggal}
                    <input
                        type="date"
                        value={tanggal}
                        onChange={(e) => muatTanggal(e.target.value)}
                        className={`${inputCls} w-auto`}
                    />
                </label>
            </div>

            <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <KartuAngka judul={s.jumlahTransaksi} isi={ringkasan.jumlah_transaksi} />
                <KartuAngka judul={s.totalSeluruh} isi={rupiah(ringkasan.total_tagihan)} />
                <KartuAngka judul={s.totalTunai} isi={rupiah(ringkasan.tunai)} />
                <KartuAngka judul={s.totalNonTunai} isi={rupiah(ringkasan.non_tunai)} />
            </div>

            <div className="mt-4">
                <Panel
                    judul={
                        penutupan
                            ? `${s.tutupKas} — ${s.kasDiharapkan} ${rupiah(angka(penutupan.kas_diharapkan))}`
                            : s.tutupKas
                    }
                >
                    <Form action="/kasir/tutup" method="post" className="px-4 py-4">
                        {({ errors, processing }) => (
                            <>
                                <input type="hidden" name="tanggal" value={ringkasan.tanggal} />
                                <div className="grid gap-4 sm:grid-cols-3">
                                    <Field label={s.kasAwal} error={errors.kas_awal}>
                                        <input
                                            name="kas_awal"
                                            type="number"
                                            min={0}
                                            required
                                            defaultValue={penutupan ? angka(penutupan.kas_awal) : 0}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.kasAktual} error={errors.kas_aktual}>
                                        <input
                                            name="kas_aktual"
                                            type="number"
                                            min={0}
                                            defaultValue={
                                                penutupan?.kas_aktual != null ? angka(penutupan.kas_aktual) : ''
                                            }
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.catatan} error={errors.catatan}>
                                        <input
                                            name="catatan"
                                            defaultValue={penutupan?.catatan ?? ''}
                                            className={inputCls}
                                        />
                                    </Field>
                                </div>
                                <div className="mt-4 flex flex-wrap items-center justify-end gap-2">
                                    {penutupan ? (
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() =>
                                                router.delete(`/kasir/tutup/${ringkasan.tanggal}`, {
                                                    preserveScroll: true,
                                                })
                                            }
                                        >
                                            {s.bukaKembali}
                                        </button>
                                    ) : null}
                                    <button type="submit" className={btnPrimary} disabled={processing}>
                                        {processing ? s.menyimpan : s.simpan}
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </Panel>
            </div>

            <div className="mt-4">
                <Panel judul={s.riwayat}>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.tanggal}</th>
                                    <th className={`${thCls} text-right`}>{s.jumlahTransaksi}</th>
                                    <th className={`${thCls} text-right`}>{s.totalSeluruh}</th>
                                    <th className={`${thCls} text-right`}>{s.totalTunai}</th>
                                    <th className={`${thCls} text-right`}>{s.totalNonTunai}</th>
                                    <th className={`${thCls} text-right`}>{s.kasDiharapkan}</th>
                                    <th className={`${thCls} text-right`}>{s.kasAktual}</th>
                                    <th className={`${thCls} text-right`}>{s.selisih}</th>
                                    <th className={thCls}>{s.penutupLabel}</th>
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {riwayat.map((r) => (
                                    <tr
                                        key={r.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3 whitespace-nowrap">{r.tanggal}</td>
                                        <td className="px-3 py-3 text-right">{r.jumlah_transaksi}</td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(angka(r.total_tagihan))}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(angka(r.tunai))}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(angka(r.non_tunai))}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(angka(r.kas_diharapkan))}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {r.kas_aktual != null ? rupiah(angka(r.kas_aktual)) : '—'}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {r.selisih != null ? rupiah(angka(r.selisih)) : '—'}
                                        </td>
                                        <td className="px-3 py-3">{r.penutup ?? '—'}</td>
                                    </tr>
                                ))}
                                {riwayat.length === 0 ? (
                                    <tr>
                                        <td colSpan={9} className="px-4 py-10 text-center text-stone-500">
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

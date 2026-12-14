import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface SepPanel {
    id: number;
    no_sep: string;
    status: string;
    status_bridging: string;
}

interface StatusSatuSehat {
    patient: string | null;
    encounter: string | null;
}

interface BarisKunjungan {
    id: number;
    nomor_register: string;
    nomor_rm: string;
    tanggal_kujungan: string;
    pasien: { id: number; nama: string; no_rm: string; no_bpjs: string | null } | null;
    poli: string | null;
    dokter: string | null;
    penjamin: string | null;
    sep: SepPanel | null;
    satusehat: StatusSatuSehat;
}

interface Props {
    daftar: Paged<BarisKunjungan>;
    saring: { q: string | null; tanggal: string | null };
    izin: { sepTerbit: boolean; sepKirim: boolean; satusehatSinkron: boolean };
}

export default function BridgingKunjungan(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.daftar;

    const [kata, setKata] = useState(props.saring.q ?? '');
    const [tanggal, setTanggal] = useState(props.saring.tanggal ?? '');

    const buka = (halaman: number) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (kata.trim()) kueri.q = kata.trim();
        if (tanggal) kueri.tanggal = tanggal;
        router.get('/bridging', kueri, { preserveScroll: true, preserveState: true });
    };

    const chip = (ada: boolean, label: string) => (
        <span
            className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${
                ada
                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                    : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'
            }`}
        >
            <span className={`size-1.5 rounded-full ${ada ? 'bg-emerald-500' : 'bg-stone-400'}`} />
            {label}
        </span>
    );

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-satellite-dish text-teal-600" aria-hidden="true" />
                {s.panelKunjungan}
            </h1>

            <form
                className="mt-4 flex flex-wrap items-end gap-2"
                onSubmit={(e) => {
                    e.preventDefault();
                    buka(1);
                }}
            >
                <Field label={s.tanggal}>
                    <input
                        type="date"
                        value={tanggal}
                        onChange={(e) => setTanggal(e.target.value)}
                        className={inputCls}
                    />
                </Field>
                <Field label={s.cari}>
                    <input
                        value={kata}
                        onChange={(e) => setKata(e.target.value)}
                        placeholder={s.cari}
                        className={inputCls}
                    />
                </Field>
                <button type="submit" className={btnSecondary}>
                    <i className="fa-solid fa-filter" aria-hidden="true" />
                    {s.filter}
                </button>
            </form>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nomorRegister}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.pasien}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.poli}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                SEP
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.statusSatusehat}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {daftar.data.map((k) => (
                            <tr key={k.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3">
                                    <p className="font-mono text-xs font-medium whitespace-nowrap">
                                        {k.nomor_register}
                                    </p>
                                    <p className="text-xs whitespace-nowrap text-stone-500">{k.tanggal_kujungan}</p>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <p className="font-medium">{k.pasien?.nama ?? '—'}</p>
                                    <p className="font-mono text-xs text-stone-500">{k.nomor_rm}</p>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{k.poli ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    {k.sep ? (
                                        <span className="inline-flex flex-col items-center gap-1">
                                            <span className="font-mono text-xs font-bold">{k.sep.no_sep}</span>
                                            <span className="rounded-full bg-stone-100 px-2 py-0.5 text-[10px] font-medium text-stone-600 dark:bg-stone-800 dark:text-stone-300">
                                                {k.sep.status_bridging}
                                            </span>
                                        </span>
                                    ) : (
                                        chip(false, s.belumDisinkron)
                                    )}
                                </td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span className="inline-flex flex-wrap justify-center gap-1.5">
                                        {chip(Boolean(k.satusehat.patient), 'Patient')}
                                        {chip(Boolean(k.satusehat.encounter), 'Encounter')}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        {!k.sep && props.izin.sepTerbit ? (
                                            <Link
                                                href={`/sep?pendaftaran=${k.id}`}
                                                className="inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-md bg-teal-600 px-2.5 py-1.5 text-xs font-medium text-white shadow-sm transition-colors hover:bg-teal-700"
                                            >
                                                <i className="fa-solid fa-id-card" aria-hidden="true" />
                                                {s.terbitkanSep}
                                            </Link>
                                        ) : null}
                                        {props.izin.satusehatSinkron ? (
                                            <button
                                                type="button"
                                                className={btnSecondary}
                                                onClick={() =>
                                                    router.post(
                                                        `/bridging/${k.id}/sinkron`,
                                                        {},
                                                        { preserveScroll: true },
                                                    )
                                                }
                                            >
                                                <i className="fa-solid fa-satellite-dish" aria-hidden="true" />
                                                {s.sinkronSatusehat}
                                            </button>
                                        ) : null}
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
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
                    <NomorHalaman aktif={daftar.current_page} total={daftar.last_page} onPilih={buka} />
                </div>
            </section>
        </AppLayout>
    );
}

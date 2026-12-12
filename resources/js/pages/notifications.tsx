import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../bahasa';

import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

type Filter = 'semua' | 'belum' | 'sudah';

interface ItemNotifikasi {
    id: number;
    judul: string;
    isi: string;
    waktu: string;
    sudahDibaca: boolean;
}

// Data notifikasi dari backend belum tersedia; halaman ini strukturnya siap diisi.
const SEMUA_NOTIFIKASI: ItemNotifikasi[] = [];

export default function Notifications() {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const TAB: { id: Filter; label: string }[] = [
        { id: 'semua', label: s.tabSemua },
        { id: 'belum', label: s.tabBelum },
        { id: 'sudah', label: s.tabSudah },
    ];
    const [filter, setFilter] = useState<Filter>('semua');
    const tampil = SEMUA_NOTIFIKASI.filter((item) =>
        filter === 'semua' ? true : filter === 'belum' ? !item.sudahDibaca : item.sudahDibaca,
    );

    return (
        <AppLayout>
            <h1 className="mt-2 text-2xl font-bold">{s.notifikasi}</h1>
            <p className="mt-1 text-sm text-stone-500">{s.notifSubjudul}</p>

            <section className="mt-6 overflow-hidden rounded-xl border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h2 className="font-semibold">{s.semuaNotifikasi}</h2>
                    <div
                        className="flex rounded-lg bg-stone-100 p-1 dark:bg-stone-800"
                        role="tablist"
                        aria-label={s.saringanAria}
                    >
                        {TAB.map((tab) => (
                            <button
                                key={tab.id}
                                type="button"
                                role="tab"
                                aria-selected={filter === tab.id}
                                onClick={() => setFilter(tab.id)}
                                className={`cursor-pointer rounded-md px-3 py-1 text-sm ${
                                    filter === tab.id
                                        ? 'bg-white font-medium shadow-sm dark:bg-stone-900'
                                        : 'text-stone-500 hover:text-stone-800 dark:text-stone-400 dark:hover:text-stone-100'
                                }`}
                            >
                                {tab.label}
                            </button>
                        ))}
                    </div>
                </div>

                {tampil.length > 0 ? (
                    <ul className="divide-y divide-stone-100 dark:divide-stone-800">
                        {tampil.map((item) => (
                            <li key={item.id} className="flex items-start gap-3 px-5 py-4">
                                <span className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200">
                                    <i className="fa-solid fa-bell text-lg" aria-hidden="true" />
                                </span>
                                <div className="min-w-0 flex-1">
                                    <p className="text-sm font-semibold">{item.judul}</p>
                                    <p className="mt-0.5 truncate text-sm text-stone-500">{item.isi}</p>
                                    <p className="mt-1 text-xs text-stone-400">{item.waktu}</p>
                                </div>
                                {!item.sudahDibaca ? (
                                    <span
                                        className="mt-2 size-2 shrink-0 rounded-full bg-teal-500"
                                        aria-label="Belum dibaca"
                                    />
                                ) : null}
                            </li>
                        ))}
                    </ul>
                ) : (
                    <div className="px-4 py-16 text-center">
                        <i
                            className="fa-solid fa-bell mx-auto text-stone-300 dark:text-stone-600 text-5xl"
                            aria-hidden="true"
                        />
                        <p className="mt-4 font-medium">{s.belumAdaNotifikasi}</p>
                        <p className="mt-1 text-sm text-stone-500">{s.notifBaruMuncul}</p>
                    </div>
                )}
            </section>
        </AppLayout>
    );
}

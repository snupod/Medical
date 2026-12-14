import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, Field, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisMenu {
    id: number;
    nama: string;
    hari: string;
    jenis: string;
    harga: number;
}

interface BarisPesan {
    id: number;
    pasien_id: number | null;
    pasien: string | null;
    nomor_register: string | null;
    tanggal: string;
    menu_id: number | null;
    menu: BarisMenu | null;
    label: string | null;
    jumlah: number;
    catatan: string | null;
}

interface PasienRingkas {
    id: number;
    nama: string;
    no_rm: string;
}

interface Props {
    menus: BarisMenu[];
    haris: string[];
    daftar: Paged<BarisPesan>;
    pasiens: PasienRingkas[];
}

export default function Gizi(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const { daftar } = props;

    const [pasienId, setPasienId] = useState('');
    const [pasienNama, setPasienNama] = useState('');
    const [label, setLabel] = useState('');
    const [menuId, setMenuId] = useState('');
    const [jumlah, setJumlah] = useState('1');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [catatan, setCatatan] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const simpan = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/gizi',
            {
                pasien_id: pasienId ? Number(pasienId) : null,
                pasien: pasienNama || null,
                label: label || null,
                menu_id: menuId ? Number(menuId) : null,
                jumlah: jumlah === '' ? null : Number(jumlah),
                tanggal,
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
                    <h1 className="mt-2 text-2xl font-bold">{s.pesanMakan}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(daftar.current_page))
                            .replace('{b}', String(daftar.last_page))
                            .replace('{n}', String(daftar.total))}
                    </p>
                </div>
                <Flash />

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Field label={s.pasien} error={galat.pasien_id}>
                            <select value={pasienId} onChange={(e) => setPasienId(e.target.value)} className={inputCls}>
                                <option value="">{s.pilih}</option>
                                {props.pasiens.map((p) => (
                                    <option key={p.id} value={p.id}>
                                        {p.no_rm} — {p.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={`${s.nama} (bila manual)`} error={galat.pasien}>
                            <input
                                value={pasienNama}
                                onChange={(e) => setPasienNama(e.target.value)}
                                maxLength={150}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.menu} error={galat.menu_id}>
                            <select value={menuId} onChange={(e) => setMenuId(e.target.value)} className={inputCls}>
                                <option value="">{s.pilih}</option>
                                {props.menus.map((m) => (
                                    <option key={m.id} value={m.id}>
                                        {m.nama} ({m.hari} · {m.jenis})
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.labelMenu} error={galat.label}>
                            <input
                                value={label}
                                onChange={(e) => setLabel(e.target.value)}
                                maxLength={120}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.jumlah} error={galat.jumlah}>
                            <input
                                type="number"
                                min={1}
                                value={jumlah}
                                onChange={(e) => setJumlah(e.target.value)}
                                className={inputCls}
                            />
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
                    <div className="mt-4 flex items-center justify-end">
                        <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                            {mengirim ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[12%]" />
                            <col className="w-[22%]" />
                            <col className="w-[22%]" />
                            <col className="w-[16%]" />
                            <col className="w-[10%]" />
                            <col />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.tanggal}</th>
                                <th className={th}>{s.pasien}</th>
                                <th className={th}>{s.menu}</th>
                                <th className={th}>{s.nomorRegister}</th>
                                <th className={th}>{s.jumlah}</th>
                                <th className={th}>{s.catatan}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {daftar.data.map((d) => (
                                <tr
                                    key={d.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{d.tanggal.slice(0, 10)}</td>
                                    <td className="px-3 py-3 break-words">{d.pasien || '—'}</td>
                                    <td className="px-3 py-3 break-words">
                                        {d.menu ? `${d.menu.nama} (${d.menu.hari} · ${d.menu.jenis})` : d.label || '—'}
                                    </td>
                                    <td className="px-3 py-3 font-mono text-xs break-all">{d.nomor_register || '—'}</td>
                                    <td className="px-3 py-3">{d.jumlah}</td>
                                    <td className="px-3 py-3 break-words text-stone-600 dark:text-stone-300">
                                        {d.catatan || '—'}
                                    </td>
                                </tr>
                            ))}
                            {daftar.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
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
                            onPilih={(n) => router.visit(`/gizi?page=${n}`, { preserveScroll: true })}
                        />
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}

import { useForm, usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisKesling {
    id: number;
    jenis: string;
    lokasi: string;
    tanggal: string;
    hasil: string;
    tindak_lanjut: string | null;
    petugas: string | null;
}

interface PetugasPilihan {
    id: number;
    nama: string;
}

interface Props {
    daftar: BarisKesling[];
    petugas: PetugasPilihan[];
}

export default function Kesling(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const form = useForm({
        jenis: 'air',
        lokasi: '',
        tanggal: '',
        hasil: 'baik',
        tindak_lanjut: '',
        petugas: '',
        petugas_id: '',
    });

    const kirim = () => {
        form.transform((d) => ({
            ...d,
            tindak_lanjut: d.tindak_lanjut || undefined,
            petugas: d.petugas || undefined,
            petugas_id: d.petugas_id === '' ? undefined : Number(d.petugas_id),
        }));
        form.post('/prog/kesling', { preserveScroll: true, onSuccess: () => form.reset() });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.kesling}</h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.jenis} error={form.errors.jenis}>
                        <select
                            value={form.data.jenis}
                            onChange={(e) => form.setData('jenis', e.target.value)}
                            className={inputCls}
                        >
                            <option value="air">Air</option>
                            <option value="jamban">Jamban</option>
                            <option value="limbah">Limbah</option>
                            <option value="vektor">Vektor</option>
                        </select>
                    </Field>
                    <Field label={s.lokasi} error={form.errors.lokasi}>
                        <input
                            value={form.data.lokasi}
                            onChange={(e) => form.setData('lokasi', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.tanggal} error={form.errors.tanggal}>
                        <input
                            type="date"
                            value={form.data.tanggal}
                            onChange={(e) => form.setData('tanggal', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.hasilPeriksa} error={form.errors.hasil}>
                        <select
                            value={form.data.hasil}
                            onChange={(e) => form.setData('hasil', e.target.value)}
                            className={inputCls}
                        >
                            <option value="baik">Baik</option>
                            <option value="cukup">Cukup</option>
                            <option value="kurang">Kurang</option>
                        </select>
                    </Field>
                    <Field label={s.petugas} error={form.errors.petugas}>
                        <select
                            value={form.data.petugas_id}
                            onChange={(e) => {
                                const p = props.petugas.find((x) => String(x.id) === e.target.value);
                                form.setData((lama) => ({
                                    ...lama,
                                    petugas_id: e.target.value,
                                    petugas: p?.nama ?? '',
                                }));
                            }}
                            className={inputCls}
                        >
                            <option value="">—</option>
                            {props.petugas.map((p) => (
                                <option key={p.id} value={p.id}>
                                    {p.nama}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <div className="sm:col-span-2">
                        <Field label={s.tindakLanjut} error={form.errors.tindak_lanjut}>
                            <input
                                value={form.data.tindak_lanjut}
                                onChange={(e) => form.setData('tindak_lanjut', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                </div>
                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirim}>
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenis}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.lokasi}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggal}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.hasilPeriksa}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.petugas}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.daftar.map((d) => (
                            <tr key={d.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 whitespace-nowrap">{d.jenis}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.lokasi}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.tanggal}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">{d.hasil}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.petugas ?? '—'}</td>
                            </tr>
                        ))}
                        {props.daftar.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>
        </AppLayout>
    );
}

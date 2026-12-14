import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ModalHapus } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface TempatTidur {
    id: number;
    nama_tempat_tidur: string;
    status: string;
    tarif_harian: number | null;
    kamar_id: number;
    nama_kamar: string | null;
    nama_ruangan: string | null;
}

interface OpsiKamar {
    id: number;
    nama_kamar: string;
    nama_ruangan: string | null;
}

interface Props {
    tempatTidurs: TempatTidur[];
    kamars: OpsiKamar[];
}

export default function KelolaTempatTidur({ tempatTidurs, kamars }: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';

    const [formTerbuka, setFormTerbuka] = useState(false);
    const [editId, setEditId] = useState<number | null>(null);
    const [hapusId, setHapusId] = useState<number | null>(null);

    const form = useForm<{
        rawat_inap_kamar_id: string;
        nama_tempat_tidur: string;
        status: string;
        tarif_harian: string;
    }>({ rawat_inap_kamar_id: '', nama_tempat_tidur: '', status: 'kosong', tarif_harian: '' });

    const labelStatus = (status: string) =>
        status === 'terisi' ? s.terisi : status === 'perbaikan' ? s.perbaikan : s.kosong;

    const kelasStatus = (status: string) =>
        status === 'terisi'
            ? 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
            : status === 'perbaikan'
              ? 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200'
              : 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200';

    const bukaTambah = () => {
        setEditId(null);
        form.clearErrors();
        form.setData({
            rawat_inap_kamar_id: kamars[0] ? String(kamars[0].id) : '',
            nama_tempat_tidur: '',
            status: 'kosong',
            tarif_harian: '',
        });
        setFormTerbuka(true);
    };

    const bukaUbah = (t: TempatTidur) => {
        setEditId(t.id);
        form.clearErrors();
        form.setData({
            rawat_inap_kamar_id: String(t.kamar_id),
            nama_tempat_tidur: t.nama_tempat_tidur,
            status: t.status,
            tarif_harian: t.tarif_harian === null ? '' : String(t.tarif_harian),
        });
        setFormTerbuka(true);
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            rawat_inap_kamar_id: Number(data.rawat_inap_kamar_id),
            tarif_harian: data.tarif_harian === '' ? null : Number(data.tarif_harian),
        }));
        const pilihan = { onSuccess: () => setFormTerbuka(false), preserveScroll: true };
        if (editId) {
            form.put(`/rawat-inap/tempat-tidur/${editId}`, pilihan);
        } else {
            form.post('/rawat-inap/tempat-tidur', pilihan);
        }
    };

    const tombolAksi =
        'inline-flex size-8 cursor-pointer items-center justify-center rounded-md border bg-white text-xs font-medium shadow-sm dark:bg-stone-800';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.tempatTidur}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {tempatTidurs.filter((t) => t.status === 'kosong').length} {s.kosong} · {tempatTidurs.length}{' '}
                        {s.tempatTidur}
                    </p>
                </div>
                <button type="button" className={btnPrimary} onClick={bukaTambah}>
                    <i className="fa-solid fa-plus" aria-hidden="true" />
                    {s.tambah}
                </button>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.namaTempatTidur}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kamar}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.ruangan}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tarifHarian}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {tempatTidurs.map((t) => (
                            <tr key={t.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{t.nama_tempat_tidur}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{t.nama_kamar ?? '—'}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{t.nama_ruangan ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center rounded-full px-2.5 py-1 text-xs font-medium ${kelasStatus(t.status)}`}
                                    >
                                        {labelStatus(t.status)}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right font-mono text-xs whitespace-nowrap">
                                    {t.tarif_harian !== null ? t.tarif_harian.toLocaleString(locale) : '—'}
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => bukaUbah(t)}
                                            title={s.ubah}
                                            aria-label={s.ubah}
                                            className={`${tombolAksi} border-stone-300 text-stone-700 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-200 dark:hover:bg-stone-700`}
                                        >
                                            <i className="fa-solid fa-pen" aria-hidden="true" />
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => setHapusId(t.id)}
                                            title={s.hapus}
                                            aria-label={s.hapus}
                                            className={`${tombolAksi} border-red-200 bg-red-50 text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70`}
                                        >
                                            <i className="fa-solid fa-trash" aria-hidden="true" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {tempatTidurs.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {formTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setFormTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={editId ? s.ubah : s.tambah}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {editId ? s.ubah : s.tambah} {s.tempatTidur}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setFormTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="min-h-0 flex-1 space-y-4 overflow-y-auto px-5 py-4">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div className="sm:col-span-2">
                                    <Field label={s.kamar}>
                                        <select
                                            value={form.data.rawat_inap_kamar_id}
                                            onChange={(e) => form.setData('rawat_inap_kamar_id', e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">—</option>
                                            {kamars.map((k) => (
                                                <option key={k.id} value={k.id}>
                                                    {k.nama_kamar} · {k.nama_ruangan ?? ''}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    {form.errors.rawat_inap_kamar_id ? (
                                        <p className="mt-1 text-xs text-red-600">{form.errors.rawat_inap_kamar_id}</p>
                                    ) : null}
                                </div>
                                <Field label={s.namaTempatTidur}>
                                    <input
                                        value={form.data.nama_tempat_tidur}
                                        onChange={(e) => form.setData('nama_tempat_tidur', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.status}>
                                    <select
                                        value={form.data.status}
                                        onChange={(e) => form.setData('status', e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="kosong">{s.kosong}</option>
                                        <option value="terisi">{s.terisi}</option>
                                        <option value="perbaikan">{s.perbaikan}</option>
                                    </select>
                                </Field>
                                <Field label={s.tarifHarian}>
                                    <input
                                        type="number"
                                        min={0}
                                        value={form.data.tarif_harian}
                                        onChange={(e) => form.setData('tarif_harian', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                            </div>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnPrimary} onClick={kirim} disabled={form.processing}>
                                {form.processing ? s.menyimpan : s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setFormTerbuka(false)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}

            <ModalHapus
                terbuka={hapusId !== null}
                judul={s.hapus}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.hapus}
                onBatal={() => setHapusId(null)}
                onYa={() => {
                    if (hapusId !== null) {
                        router.delete(`/rawat-inap/tempat-tidur/${hapusId}`, { preserveScroll: true });
                    }
                    setHapusId(null);
                }}
            />
        </AppLayout>
    );
}

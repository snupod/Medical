import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { ambilJson, GalatApi } from '../../../api';
import { kamus } from '../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
} from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisSep {
    id: number;
    no_sep: string;
    no_kartu: string;
    no_rm: string | null;
    nama_pasien: string;
    tanggal_sep: string;
    jenis_pelayanan: string;
    status: string;
    status_bridging: string;
    pasien: { id: number; nama: string; no_rm: string; no_bpjs: string | null } | null;
}

interface PasienPilihan {
    id: number;
    nama: string;
    no_rm: string;
    no_bpjs: string | null;
}

interface KunjunganPilihan {
    id: number;
    nomor_register: string;
    nomor_rm: string;
    pasien_id: number | null;
    tanggal_kujungan: string;
    poli_id: number | null;
    dokter_id: number | null;
}

interface Peserta {
    no_kartu: string;
    nama: string;
    nik: string;
    no_rm: string;
    tanggal_lahir: string;
    jenis_kelamin: string;
    hak_kelas: string;
    status_peserta: string;
    jenis_peserta: string;
    provider: string;
    kode_provider: string;
}

interface Rujukan {
    no_rujukan: string;
    tanggal_rujukan: string;
    diagnosa: string;
    nama_diagnosa: string;
    poli: string;
    nama_poli: string;
    jenis_pelayanan: string;
    kelas_rawat: string;
    ppk_rujukan: string;
    nama_ppk_rujukan: string;
    no_kartu: string;
    nama_peserta: string;
}

interface Props {
    daftar: Paged<BarisSep>;
    pendaftaranTerpilih: number | null;
    saring: { q: string | null };
    pasiens: PasienPilihan[];
    pendaftarans: KunjunganPilihan[];
    izin: { sepTerbit: boolean; sepKirim: boolean; satusehatSinkron: boolean };
}

const awalForm = {
    pasien_id: '',
    pendaftaran_id: '',
    no_sep: '',
    no_kartu: '',
    no_rm: '',
    nama_pasien: '',
    tanggal_sep: '',
    jenis_pelayanan: 'rajal',
    kelas_rawat: '',
    kode_diagnosa: '',
    kode_poli: '',
    kode_dokter: '',
    no_rujukan: '',
    ppk_rujukan: '',
    tgl_rujukan: '',
    asal_rujukan: '',
    catatan: '',
};

export default function Sep(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.daftar;

    const [kata, setKata] = useState(props.saring.q ?? '');
    const [hapusId, setHapusId] = useState<number | null>(null);
    const [galatCari, setGalatCari] = useState('');

    const form = useForm({ ...awalForm });

    const cariPeserta = async () => {
        setGalatCari('');
        const kartu = form.data.no_kartu.trim();
        if (!kartu) return;
        try {
            const balasan = await ambilJson<{ data: Peserta }>(`/sep/peserta/${encodeURIComponent(kartu)}`);
            const p = balasan.data;
            form.setData((lama) => ({
                ...lama,
                nama_pasien: p.nama,
                no_rm: p.no_rm,
                kelas_rawat: p.hak_kelas,
            }));
        } catch (e) {
            setGalatCari(e instanceof GalatApi ? e.message : s.galatMuat);
        }
    };

    const cariRujukan = async () => {
        setGalatCari('');
        const no = form.data.no_rujukan.trim();
        if (!no) return;
        try {
            const balasan = await ambilJson<{ data: Rujukan }>(`/sep/rujukan/${encodeURIComponent(no)}`);
            const r = balasan.data;
            form.setData((lama) => ({
                ...lama,
                tgl_rujukan: r.tanggal_rujukan.slice(0, 10),
                kode_diagnosa: r.diagnosa,
                kode_poli: r.poli,
                kelas_rawat: r.kelas_rawat,
                ppk_rujukan: r.ppk_rujukan,
                jenis_pelayanan: r.jenis_pelayanan === 'ranap' ? 'ranap' : 'rajal',
            }));
        } catch (e) {
            setGalatCari(e instanceof GalatApi ? e.message : s.galatMuat);
        }
    };

    const pilihPasien = (id: string) => {
        const p = props.pasiens.find((x) => String(x.id) === id);
        form.setData((lama) => ({
            ...lama,
            pasien_id: id,
            nama_pasien: p?.nama ?? lama.nama_pasien,
            no_rm: p?.no_rm ?? lama.no_rm,
            no_kartu: p?.no_bpjs ?? lama.no_kartu,
        }));
    };

    const pilihKunjungan = (id: string) => {
        const k = props.pendaftarans.find((x) => String(x.id) === id);
        form.setData((lama) => ({
            ...lama,
            pendaftaran_id: id,
            tanggal_sep: k ? k.tanggal_kujungan.slice(0, 10) : lama.tanggal_sep,
            no_rm: k?.nomor_rm ?? lama.no_rm,
        }));
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            pasien_id: data.pasien_id === '' ? null : Number(data.pasien_id),
            pendaftaran_id: data.pendaftaran_id === '' ? null : Number(data.pendaftaran_id),
            tgl_rujukan: data.tgl_rujukan === '' ? null : data.tgl_rujukan,
        }));
        form.post('/sep', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    };

    const bukaHalaman = (halaman: number) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (kata.trim()) kueri.q = kata.trim();
        router.get('/sep', kueri, { preserveScroll: true, preserveState: true });
    };

    return (
        <AppLayout>
            <Flash />

            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.noSep}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {daftar.total} {s.sep}
                    </p>
                </div>
                <form
                    className="flex gap-2"
                    onSubmit={(e) => {
                        e.preventDefault();
                        bukaHalaman(1);
                    }}
                >
                    <div className="relative w-64">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-base text-stone-400"
                            aria-hidden="true"
                        />
                        <input
                            value={kata}
                            onChange={(e) => setKata(e.target.value)}
                            placeholder={s.cari}
                            aria-label={s.cari}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <button type="submit" className={btnSecondary}>
                        {s.cari}
                    </button>
                </form>
            </div>

            {props.izin.sepTerbit ? (
                <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-id-card text-teal-600" aria-hidden="true" />
                        {s.terbitkanSep}
                    </h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        <Field label={s.pasien} error={form.errors.pasien_id}>
                            <select
                                value={form.data.pasien_id}
                                onChange={(e) => pilihPasien(e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.pasiens.map((p) => (
                                    <option key={p.id} value={p.id}>
                                        {p.nama} ({p.no_rm})
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.kunjungan} error={form.errors.pendaftaran_id}>
                            <select
                                value={form.data.pendaftaran_id}
                                onChange={(e) => pilihKunjungan(e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.pendaftarans.map((k) => (
                                    <option key={k.id} value={k.id}>
                                        {k.nomor_register} · {k.tanggal_kujungan}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.noSep} error={form.errors.no_sep}>
                            <input
                                value={form.data.no_sep}
                                onChange={(e) => form.setData('no_sep', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.tanggalSep} error={form.errors.tanggal_sep}>
                            <input
                                type="date"
                                value={form.data.tanggal_sep}
                                onChange={(e) => form.setData('tanggal_sep', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <div>
                            <Field label={s.nomorKartu} error={form.errors.no_kartu}>
                                <input
                                    value={form.data.no_kartu}
                                    onChange={(e) => form.setData('no_kartu', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <button
                                type="button"
                                className={`${btnSecondary} mt-1.5 w-full justify-center`}
                                onClick={() => void cariPeserta()}
                            >
                                <i className="fa-solid fa-magnifying-glass" aria-hidden="true" />
                                {s.cariPeserta}
                            </button>
                        </div>
                        <Field label={s.nama} error={form.errors.nama_pasien}>
                            <input
                                value={form.data.nama_pasien}
                                onChange={(e) => form.setData('nama_pasien', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.nomorRm} error={form.errors.no_rm}>
                            <input
                                value={form.data.no_rm}
                                onChange={(e) => form.setData('no_rm', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.jenisPelayanan} error={form.errors.jenis_pelayanan}>
                            <select
                                value={form.data.jenis_pelayanan}
                                onChange={(e) => form.setData('jenis_pelayanan', e.target.value)}
                                className={inputCls}
                            >
                                <option value="rajal">{s.rawatJalan}</option>
                                <option value="ranap">{s.rawatInap}</option>
                            </select>
                        </Field>
                        <Field label={s.kelasRawat} error={form.errors.kelas_rawat}>
                            <input
                                value={form.data.kelas_rawat}
                                onChange={(e) => form.setData('kelas_rawat', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.kodeDiagnosa} error={form.errors.kode_diagnosa}>
                            <input
                                value={form.data.kode_diagnosa}
                                onChange={(e) => form.setData('kode_diagnosa', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.kodePoli} error={form.errors.kode_poli}>
                            <input
                                value={form.data.kode_poli}
                                onChange={(e) => form.setData('kode_poli', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.kodeDokter} error={form.errors.kode_dokter}>
                            <input
                                value={form.data.kode_dokter}
                                onChange={(e) => form.setData('kode_dokter', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <div>
                            <Field label={s.noRujukan} error={form.errors.no_rujukan}>
                                <input
                                    value={form.data.no_rujukan}
                                    onChange={(e) => form.setData('no_rujukan', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <button
                                type="button"
                                className={`${btnSecondary} mt-1.5 w-full justify-center`}
                                onClick={() => void cariRujukan()}
                            >
                                <i className="fa-solid fa-magnifying-glass" aria-hidden="true" />
                                {s.cariRujukan}
                            </button>
                        </div>
                        <Field label={s.ppkRujukan} error={form.errors.ppk_rujukan}>
                            <input
                                value={form.data.ppk_rujukan}
                                onChange={(e) => form.setData('ppk_rujukan', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.tglRujukan} error={form.errors.tgl_rujukan}>
                            <input
                                type="date"
                                value={form.data.tgl_rujukan}
                                onChange={(e) => form.setData('tgl_rujukan', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.asalRujukan} error={form.errors.asal_rujukan}>
                            <input
                                value={form.data.asal_rujukan}
                                onChange={(e) => form.setData('asal_rujukan', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <div className="sm:col-span-2">
                            <Field label={s.catatan} error={form.errors.catatan}>
                                <input
                                    value={form.data.catatan}
                                    onChange={(e) => form.setData('catatan', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                    </div>

                    {galatCari ? (
                        <p className="mt-4 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                            <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                            {galatCari}
                        </p>
                    ) : null}

                    <div className="mt-5 flex justify-end">
                        <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirim}>
                            {form.processing ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>
            ) : null}

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.noSep}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.pasien}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nomorKartu}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggalSep}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenisPelayanan}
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
                        {daftar.data.map((row) => (
                            <tr key={row.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{row.no_sep}</td>
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <p className="font-medium">{row.nama_pasien}</p>
                                    <p className="font-mono text-xs text-stone-500">{row.no_rm ?? ''}</p>
                                </td>
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{row.no_kartu}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{row.tanggal_sep}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{row.jenis_pelayanan}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span className="inline-flex items-center rounded-full bg-stone-100 px-2.5 py-1 text-xs font-medium text-stone-700 dark:bg-stone-800 dark:text-stone-200">
                                        {row.status_bridging}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        {props.izin.sepKirim ? (
                                            <button
                                                type="button"
                                                title={s.kirimSep}
                                                aria-label={s.kirimSep}
                                                className="inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-md bg-teal-600 px-2.5 py-1.5 text-xs font-medium text-white shadow-sm transition-colors hover:bg-teal-700"
                                                onClick={() =>
                                                    router.post(`/sep/${row.id}/kirim`, {}, { preserveScroll: true })
                                                }
                                            >
                                                <i className="fa-solid fa-paper-plane" aria-hidden="true" />
                                                {s.kirimSep}
                                            </button>
                                        ) : null}
                                        <button
                                            type="button"
                                            onClick={() => setHapusId(row.id)}
                                            title={s.hapus}
                                            aria-label={s.hapus}
                                            className="inline-flex size-8 cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 text-xs text-red-700 shadow-sm transition-colors hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70"
                                        >
                                            <i className="fa-solid fa-trash" aria-hidden="true" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
                            <tr>
                                <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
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

            <ModalHapus
                terbuka={hapusId !== null}
                judul={s.hapus}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.hapus}
                onBatal={() => setHapusId(null)}
                onYa={() => {
                    if (hapusId !== null) {
                        router.delete(`/sep/${hapusId}`, { preserveScroll: true });
                    }
                    setHapusId(null);
                }}
            />
        </AppLayout>
    );
}

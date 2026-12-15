import { useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../components/Controls';
import type { SharedProps } from '../../../types';

interface Opsi {
    id: number;
    nama: string;
}

interface GoldarOpsi extends Opsi {
    rhesus: string;
}

interface PoliOpsi {
    id: number;
    nama: string;
    kode: string;
}

interface DokterOpsi {
    id: number;
    nama: string;
    poli: string;
}

interface Props {
    kelamin: Opsi[];
    goldar: GoldarOpsi[];
    pernikahan: Opsi[];
    polis: PoliOpsi[];
    dokters: DokterOpsi[];
}

function hariIni(): string {
    const d = new Date();
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

function jamIni(): string {
    const d = new Date();
    return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
}

export default function PendaftaranOnline(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const nomorAntrian = page.props.flash.nomor_antrian;

    const [tab, setTab] = useState<'antrean' | 'baru'>('antrean');

    const formAntrean = useForm({
        penjamin: 'umum',
        search: '',
        poli_id: '',
        dokter_id: '',
        tanggal: hariIni(),
        jam: jamIni(),
        jenis_kunjungan: 'sakit',
        perawatan: 'rawat_jalan',
    });

    const formBaru = useForm({
        nama: '',
        nik: '',
        tgl_lahir: '',
        kelamin: '',
        telepon: '',
        alamat: '',
        goldar: '',
        pernikahan: '',
        poli_id: '',
    });

    const dokterUntukPoli = props.dokters.filter((d) => String(d.poli) === formAntrean.data.poli_id);

    const kirimAntrean = () => {
        formAntrean.transform((d) => ({
            ...d,
            poli_id: Number(d.poli_id),
            dokter_id: d.dokter_id === '' ? undefined : Number(d.dokter_id),
        }));
        formAntrean.post('/pendaftaran-online/ambil-antrian', { preserveScroll: true });
    };

    const kirimBaru = () => {
        formBaru.transform((d) => ({
            ...d,
            kelamin: Number(d.kelamin),
            goldar: d.goldar === '' ? undefined : Number(d.goldar),
            pernikahan: d.pernikahan === '' ? undefined : Number(d.pernikahan),
            poli_id: d.poli_id === '' ? undefined : Number(d.poli_id),
        }));
        formBaru.post('/pendaftaran-online/add', { preserveScroll: true });
    };

    const tabCls = (aktif: boolean) =>
        `flex-1 cursor-pointer rounded-lg px-4 py-2.5 text-sm font-semibold transition-colors ${
            aktif
                ? 'bg-teal-600 text-white shadow-sm'
                : 'text-stone-600 hover:bg-stone-100 dark:text-stone-300 dark:hover:bg-stone-800'
        }`;

    return (
        <div className="flex min-h-screen items-start justify-center bg-gradient-to-br from-blue-800 via-cyan-600 to-teal-500 px-4 py-10">
            <main className="w-full max-w-2xl rounded-2xl bg-white p-6 shadow-2xl sm:p-8 dark:bg-stone-900">
                <div className="text-center">
                    <h1 className="bg-gradient-to-r from-blue-700 via-cyan-600 to-teal-500 bg-clip-text text-3xl font-extrabold text-transparent">
                        {s.pendaftaranOnline}
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">{s.ambilAntrian}</p>
                </div>

                <Flash />

                {nomorAntrian ? (
                    <div className="mt-5 rounded-xl border border-teal-200 bg-teal-50 px-4 py-5 text-center dark:border-teal-900 dark:bg-teal-950/30">
                        <p className="text-xs font-bold tracking-[0.25em] text-teal-700 uppercase dark:text-teal-300">
                            {s.nomorAntrianAnda}
                        </p>
                        <p className="mt-1 font-mono text-5xl font-black text-teal-700 dark:text-teal-300">
                            {nomorAntrian}
                        </p>
                        {page.props.flash.no_rm && page.props.flash.tanggal_daftar ? (
                            <a
                                href={`/pendaftaran-online/cetak-antrian?${new URLSearchParams({
                                    no_rm: page.props.flash.no_rm,
                                    nomor_antrian: nomorAntrian,
                                    tanggal_daftar: page.props.flash.tanggal_daftar,
                                    poli: page.props.flash.poli_nama ?? '',
                                    dokter: page.props.flash.dokter_nama ?? '',
                                }).toString()}`}
                                target="_blank"
                                rel="noreferrer"
                                className="mt-3 inline-flex items-center gap-2 rounded-lg bg-teal-600 px-4 py-2 text-sm font-semibold text-white"
                            >
                                <i className="fa-solid fa-print" aria-hidden="true" />
                                Cetak Nomor Antrian
                            </a>
                        ) : null}
                    </div>
                ) : null}

                <div className="mt-5 flex gap-2 rounded-xl bg-stone-100 p-1.5 dark:bg-stone-800">
                    <button type="button" className={tabCls(tab === 'antrean')} onClick={() => setTab('antrean')}>
                        <i className="fa-solid fa-ticket mr-1.5" aria-hidden="true" />
                        {s.ambilAntrian}
                    </button>
                    <button type="button" className={tabCls(tab === 'baru')} onClick={() => setTab('baru')}>
                        <i className="fa-solid fa-user-plus mr-1.5" aria-hidden="true" />
                        {s.pasienBaru}
                    </button>
                </div>

                {tab === 'antrean' ? (
                    <div className="mt-5 space-y-4">
                        <Field label={s.cariPasien} error={formAntrean.errors.search}>
                            <input
                                value={formAntrean.data.search}
                                onChange={(e) => formAntrean.setData('search', e.target.value)}
                                placeholder={s.cariPasien}
                                className={inputCls}
                            />
                        </Field>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label={s.penjamin} error={formAntrean.errors.penjamin}>
                                <select
                                    value={formAntrean.data.penjamin}
                                    onChange={(e) => formAntrean.setData('penjamin', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="umum">{s.umum}</option>
                                    <option value="bpjs">BPJS</option>
                                </select>
                            </Field>
                            <Field label={s.poli} error={formAntrean.errors.poli_id}>
                                <select
                                    value={formAntrean.data.poli_id}
                                    onChange={(e) => {
                                        formAntrean.setData('poli_id', e.target.value);
                                        formAntrean.setData('dokter_id', '');
                                    }}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.polis.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.dokter} error={formAntrean.errors.dokter_id}>
                                <select
                                    value={formAntrean.data.dokter_id}
                                    onChange={(e) => formAntrean.setData('dokter_id', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {dokterUntukPoli.map((d) => (
                                        <option key={d.id} value={d.id}>
                                            {d.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.tanggal} error={formAntrean.errors.tanggal}>
                                <input
                                    type="date"
                                    value={formAntrean.data.tanggal}
                                    onChange={(e) => formAntrean.setData('tanggal', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.jam} error={formAntrean.errors.jam}>
                                <input
                                    type="time"
                                    value={formAntrean.data.jam}
                                    onChange={(e) => formAntrean.setData('jam', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.jenisKunjungan} error={formAntrean.errors.jenis_kunjungan}>
                                <select
                                    value={formAntrean.data.jenis_kunjungan}
                                    onChange={(e) => formAntrean.setData('jenis_kunjungan', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="sakit">{s.sakit}</option>
                                    <option value="sehat">{s.sehat}</option>
                                </select>
                            </Field>
                            <Field label={s.perawatan} error={formAntrean.errors.perawatan}>
                                <select
                                    value={formAntrean.data.perawatan}
                                    onChange={(e) => formAntrean.setData('perawatan', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="rawat_jalan">{s.rawatJalan}</option>
                                    <option value="rawat_inap">{s.rawatInap}</option>
                                    <option value="igd">{s.igd}</option>
                                    <option value="promotif_preventif">{s.promotifPreventif}</option>
                                    <option value="ranap_kebidanan">{s.ranapKebidanan}</option>
                                </select>
                            </Field>
                        </div>
                        <button
                            type="button"
                            className={`${btnPrimary} w-full justify-center`}
                            disabled={formAntrean.processing}
                            onClick={kirimAntrean}
                        >
                            <i className="fa-solid fa-ticket" aria-hidden="true" />
                            {formAntrean.processing ? s.menyimpan : s.ambilAntrian}
                        </button>
                    </div>
                ) : (
                    <div className="mt-5 space-y-4">
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label={s.nama} error={formBaru.errors.nama}>
                                <input
                                    value={formBaru.data.nama}
                                    onChange={(e) => formBaru.setData('nama', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label="NIK" error={formBaru.errors.nik}>
                                <input
                                    value={formBaru.data.nik}
                                    onChange={(e) => formBaru.setData('nik', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.tanggalLahir} error={formBaru.errors.tgl_lahir}>
                                <input
                                    type="date"
                                    value={formBaru.data.tgl_lahir}
                                    onChange={(e) => formBaru.setData('tgl_lahir', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.kelamin} error={formBaru.errors.kelamin}>
                                <select
                                    value={formBaru.data.kelamin}
                                    onChange={(e) => formBaru.setData('kelamin', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.kelamin.map((k) => (
                                        <option key={k.id} value={k.id}>
                                            {k.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.telepon} error={formBaru.errors.telepon}>
                                <input
                                    value={formBaru.data.telepon}
                                    onChange={(e) => formBaru.setData('telepon', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.goldar} error={formBaru.errors.goldar}>
                                <select
                                    value={formBaru.data.goldar}
                                    onChange={(e) => formBaru.setData('goldar', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.goldar.map((g) => (
                                        <option key={g.id} value={g.id}>
                                            {g.nama}
                                            {g.rhesus}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.pernikahan} error={formBaru.errors.pernikahan}>
                                <select
                                    value={formBaru.data.pernikahan}
                                    onChange={(e) => formBaru.setData('pernikahan', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.pernikahan.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={s.poli} error={formBaru.errors.poli_id}>
                                <select
                                    value={formBaru.data.poli_id}
                                    onChange={(e) => formBaru.setData('poli_id', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.polis.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <div className="sm:col-span-2">
                                <Field label={s.alamat} error={formBaru.errors.alamat}>
                                    <input
                                        value={formBaru.data.alamat}
                                        onChange={(e) => formBaru.setData('alamat', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                            </div>
                        </div>
                        <button
                            type="button"
                            className={`${btnPrimary} w-full justify-center`}
                            disabled={formBaru.processing}
                            onClick={kirimBaru}
                        >
                            <i className="fa-solid fa-user-plus" aria-hidden="true" />
                            {formBaru.processing ? s.menyimpan : s.pasienBaru}
                        </button>
                    </div>
                )}
            </main>
        </div>
    );
}

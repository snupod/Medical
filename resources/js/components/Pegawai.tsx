import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type InputHTMLAttributes, type ReactNode } from 'react';

import { ambilJson, GalatApi, kirimJson } from '../api';
import { isi, kamus } from '../bahasa';
import type { Paged, SharedProps } from '../types';
import { btnPrimary, btnSecondary, Field, inputCls, ModalHapus, NomorHalaman, ToastLokal } from './Controls';

export interface Opsi {
    id: number;
    nama: string;
}

export interface Wilayah {
    id: number;
    name: string;
    code: string;
}

export interface BarisJadwal {
    id: number;
    hari: string;
    jam_mulai: string | null;
    jam_selesai: string | null;
    kuota: number;
    aktif: boolean;
}

export interface BarisPegawai {
    id: number;
    nama: string;
    profile: string | null;
    nik: string | null;
    npwp: string | null;
    tgl_masuk: string | null;
    tanggal_lahir: string | null;
    status_pegawaian: number | null;
    namastatuspegawai: { id: number; nama: string } | null;
    tempat_lahir: string | null;
    alamat: string | null;
    rt: number | null;
    rw: number | null;
    kode_pos: number | null;
    kewarganegaraan: string;
    seks: string | null;
    agama: string | null;
    pendidikan: string | null;
    goldar: number | null;
    pernikahan: string | null;
    telepon: string | null;
    provinsi_kode: string | null;
    kabupaten_kode: string | null;
    kecamatan_kode: string | null;
    desa_kode: string | null;
    suku: number | null;
    bahasa: number | null;
    bangsa: number | null;
    namauser: { id: number; name: string } | null;
    verifikasi: number | null;
    kode: string | null;
    kode_satu: string | null;
    poli: string | null;
    namapoli: { id: number; nama: string; kode: string | null } | null;
    sip: string | null;
    exp_spri: string | null;
    str: string | null;
    exp_str: string | null;
    foto: string | null;
    jadwals: BarisJadwal[];
}

export interface PilihanPegawai {
    posker: Opsi[];
    provinsi: Wilayah[];
    kelamin: Opsi[];
    goldar: (Opsi & { rhesus: string })[];
    pernikahan: Opsi[];
    agama: Opsi[];
    pendidikan: Opsi[];
    suku: Opsi[];
    bangsa: Opsi[];
    bahasa: Opsi[];
}

export type JenisPegawai = 'staff' | 'dokter' | 'perawat';

export interface KartuStatistikData {
    label: string;
    nilai: number;
    ikon: string;
    wadahIkon: string;
}

export function KartuStatistik({ label, nilai, ikon, wadahIkon, locale }: KartuStatistikData & { locale: string }) {
    return (
        <div className="group rounded-xl border border-stone-200 bg-white p-5 shadow-sm transition-shadow hover:shadow-md dark:border-stone-800 dark:bg-stone-900">
            <div className="flex items-start justify-between gap-3">
                <p className="text-sm text-stone-500">{label}</p>
                <span className={`flex size-10 shrink-0 items-center justify-center rounded-lg ${wadahIkon}`}>
                    <i
                        className={`${ikon} text-lg transition-transform duration-200 group-hover:scale-110`}
                        aria-hidden="true"
                    />
                </span>
            </div>
            <p className="mt-1 text-2xl font-bold">{nilai.toLocaleString(locale)}</p>
        </div>
    );
}

export function formatTanggal(nilai: string | null, locale: string): string {
    if (!nilai) return '—';
    const tanggal = new Date(`${nilai.slice(0, 10)}T00:00:00`);
    if (Number.isNaN(tanggal.getTime())) return nilai;
    return tanggal.toLocaleDateString(locale, { day: '2-digit', month: 'short', year: 'numeric' });
}

function inisial(nama: string): string {
    return nama
        .split(' ')
        .map((kata) => kata[0])
        .filter(Boolean)
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

const HARI = ['Senin', 'Selasa', 'Rabu', 'Kamis', 'Jumat', 'Sabtu', 'Minggu'];

function teks(nilai: string | number | null | undefined): string {
    return nilai == null ? '' : String(nilai);
}

function awalForm(p: BarisPegawai | null): Record<string, string> {
    if (!p) return { kewarganegaraan: 'wni' };
    return {
        nama: p.nama,
        kode: teks(p.kode),
        kode_satu: teks(p.kode_satu),
        nik: teks(p.nik),
        npwp: teks(p.npwp),
        poli: teks(p.poli),
        tgl_masuk: teks(p.tgl_masuk).slice(0, 10),
        status_pegawaian: teks(p.status_pegawaian),
        sip: teks(p.sip),
        exp_spri: teks(p.exp_spri).slice(0, 10),
        str: teks(p.str),
        exp_str: teks(p.exp_str).slice(0, 10),
        tempat_lahir: teks(p.tempat_lahir),
        tanggal_lahir: teks(p.tanggal_lahir).slice(0, 10),
        alamat: teks(p.alamat),
        rt: teks(p.rt),
        rw: teks(p.rw),
        kode_pos: teks(p.kode_pos),
        kewarganegaraan: p.kewarganegaraan || 'wni',
        seks: teks(p.seks),
        agama: teks(p.agama),
        pendidikan: teks(p.pendidikan),
        goldar: teks(p.goldar),
        pernikahan: teks(p.pernikahan),
        telepon: teks(p.telepon),
        suku: teks(p.suku),
        bahasa: teks(p.bahasa),
        bangsa: teks(p.bangsa),
        provinsi: teks(p.provinsi_kode),
        kabupaten: teks(p.kabupaten_kode),
        kecamatan: teks(p.kecamatan_kode),
        desa: teks(p.desa_kode),
    };
}

/** Form tambah/ubah pegawai bersama (staff, dokter, perawat); wilayah berantai lewat endpoint pasien. */
export function FormPegawai({
    jenis,
    pilihan,
    poli,
    awal,
    onTutup,
}: {
    jenis: JenisPegawai;
    pilihan: PilihanPegawai;
    poli?: Opsi[];
    awal: BarisPegawai | null;
    onTutup: () => void;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [nilai, setNilai] = useState<Record<string, string>>(() => awalForm(awal));
    const [foto, setFoto] = useState<File | null>(null);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);
    const [kabupatenList, setKabupatenList] = useState<Wilayah[]>([]);
    const [kecamatanList, setKecamatanList] = useState<Wilayah[]>([]);
    const [desaList, setDesaList] = useState<Wilayah[]>([]);

    const muatWilayah = async (p: BarisPegawai) => {
        const awalan = pilihan.provinsi.find((w) => w.code === p.provinsi_kode);
        if (!awalan) return;
        const kabupaten = await ambilJson<Wilayah[]>(`/pasien/kabupaten/${awalan.id}`).catch(() => []);
        setKabupatenList(kabupaten);
        const kab = kabupaten.find((w) => w.code === p.kabupaten_kode);
        if (!kab) return;
        const kecamatan = await ambilJson<Wilayah[]>(`/pasien/kecamatan/${kab.id}`).catch(() => []);
        setKecamatanList(kecamatan);
        const kec = kecamatan.find((w) => w.code === p.kecamatan_kode);
        if (!kec) return;
        setDesaList(await ambilJson<Wilayah[]>(`/pasien/desa/${kec.id}`).catch(() => []));
    };

    useEffect(() => {
        if (awal) void muatWilayah(awal);
        // Sekali saat modal dibuka.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    const ubah = (kunci: string, v: string) => setNilai((lama) => ({ ...lama, [kunci]: v }));

    const pilihProvinsi = async (kode: string) => {
        ubah('provinsi', kode);
        setNilai((lama) => ({ ...lama, kabupaten: '', kecamatan: '', desa: '' }));
        setKabupatenList([]);
        setKecamatanList([]);
        setDesaList([]);
        const w = pilihan.provinsi.find((p) => p.code === kode);
        if (w) setKabupatenList(await ambilJson<Wilayah[]>(`/pasien/kabupaten/${w.id}`).catch(() => []));
    };

    const pilihKabupaten = async (kode: string) => {
        ubah('kabupaten', kode);
        setNilai((lama) => ({ ...lama, kecamatan: '', desa: '' }));
        setKecamatanList([]);
        setDesaList([]);
        const w = kabupatenList.find((k) => k.code === kode);
        if (w) setKecamatanList(await ambilJson<Wilayah[]>(`/pasien/kecamatan/${w.id}`).catch(() => []));
    };

    const pilihKecamatan = async (kode: string) => {
        ubah('kecamatan', kode);
        setNilai((lama) => ({ ...lama, desa: '' }));
        setDesaList([]);
        const w = kecamatanList.find((k) => k.code === kode);
        if (w) setDesaList(await ambilJson<Wilayah[]>(`/pasien/desa/${w.id}`).catch(() => []));
    };

    const simpan = () => {
        const data = new FormData();
        for (const [kunci, v] of Object.entries(nilai)) data.append(kunci, v);
        if (foto) data.append(jenis === 'dokter' ? 'foto' : 'profile', foto);
        setMengirim(true);
        setGalat({});
        router.post(awal ? `/sdm/${jenis}/${awal.id}` : `/sdm/${jenis}`, data, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: onTutup,
            onError: (e) => setGalat(e),
            onFinish: () => setMengirim(false),
        });
    };

    const opsi = (daftar: Opsi[]) => (
        <>
            <option value="">{s.pilih}</option>
            {daftar.map((o) => (
                <option key={o.id} value={o.id}>
                    {o.nama}
                </option>
            ))}
        </>
    );

    const field = (kunci: string, label: string, isiField: ReactNode) => (
        <Field label={label} error={galat[kunci]}>
            {isiField}
        </Field>
    );

    const input = (kunci: string, props: InputHTMLAttributes<HTMLInputElement> = {}) => (
        <input
            value={nilai[kunci] ?? ''}
            onChange={(e) => ubah(kunci, e.target.value)}
            className={inputCls}
            {...props}
        />
    );

    const pilih = (kunci: string, daftar: ReactNode, onChange?: (v: string) => void) => (
        <select
            value={nilai[kunci] ?? ''}
            onChange={(e) => (onChange ? onChange(e.target.value) : ubah(kunci, e.target.value))}
            className={inputCls}
        >
            {daftar}
        </select>
    );

    const judul = awal ? `${s.ubah} ${awal.nama}` : `${s.tambah}`;

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
            onMouseDown={(e) => {
                if (e.target === e.currentTarget) onTutup();
            }}
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label={judul}
                className="flex max-h-[calc(100vh-2rem)] w-full max-w-3xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
            >
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h2 className="font-semibold">{judul}</h2>
                    <button
                        type="button"
                        onClick={onTutup}
                        aria-label={s.tutup}
                        className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                    </button>
                </div>
                <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                    {field('nama', s.nama, input('nama', { required: true, maxLength: 255 }))}
                    {jenis === 'dokter'
                        ? field('kode', s.kode, input('kode', { required: true, maxLength: 20 }))
                        : null}
                    {jenis === 'dokter' ? field('kode_satu', s.kodeSatu, input('kode_satu', { maxLength: 20 })) : null}
                    {field('nik', s.nik, input('nik', { maxLength: 16 }))}
                    {field('npwp', s.npwp, input('npwp', { maxLength: 20 }))}
                    {jenis === 'dokter' && poli ? field('poli', s.poli, pilih('poli', opsi(poli))) : null}
                    {field('tgl_masuk', s.tglMasuk, input('tgl_masuk', { type: 'date' }))}
                    {field('status_pegawaian', s.posker, pilih('status_pegawaian', opsi(pilihan.posker)))}
                    {field('tempat_lahir', s.tempatLahir, input('tempat_lahir', { maxLength: 100 }))}
                    {field('tanggal_lahir', s.tanggalLahir, input('tanggal_lahir', { type: 'date' }))}
                    {jenis === 'dokter' ? (
                        <>
                            {field('sip', s.sip, input('sip', { maxLength: 50 }))}
                            {field('exp_spri', `${s.sip} ${s.berlakuSampai}`, input('exp_spri', { type: 'date' }))}
                            {field('str', s.str, input('str', { maxLength: 50 }))}
                            {field('exp_str', `${s.str} ${s.berlakuSampai}`, input('exp_str', { type: 'date' }))}
                        </>
                    ) : null}
                    {field(
                        'seks',
                        s.jenisKelamin,
                        jenis === 'dokter'
                            ? pilih('seks', opsi(pilihan.kelamin))
                            : pilih(
                                  'seks',
                                  <>
                                      <option value="">{s.pilih}</option>
                                      <option value="L">{s.lakiLaki}</option>
                                      <option value="P">{s.perempuan}</option>
                                  </>,
                              ),
                    )}
                    {field('agama', s.agama, pilih('agama', opsi(pilihan.agama)))}
                    {field('pendidikan', s.navPendidikan, pilih('pendidikan', opsi(pilihan.pendidikan)))}
                    {field(
                        'goldar',
                        s.goldar,
                        <select
                            value={nilai.goldar ?? ''}
                            onChange={(e) => ubah('goldar', e.target.value)}
                            className={inputCls}
                        >
                            <option value="">{s.pilih}</option>
                            {pilihan.goldar.map((g) => (
                                <option key={g.id} value={g.id}>
                                    {g.nama} {g.rhesus}
                                </option>
                            ))}
                        </select>,
                    )}
                    {field('pernikahan', s.pernikahan, pilih('pernikahan', opsi(pilihan.pernikahan)))}
                    {field('kewarganegaraan', s.kewarganegaraan, input('kewarganegaraan', { maxLength: 50 }))}
                    {field('telepon', s.telepon, input('telepon', { maxLength: 15 }))}
                    {field('suku', s.suku, pilih('suku', opsi(pilihan.suku)))}
                    {field('bangsa', s.bangsa, pilih('bangsa', opsi(pilihan.bangsa)))}
                    {field('bahasa', s.bahasa, pilih('bahasa', opsi(pilihan.bahasa)))}
                    {field('alamat', s.alamat, input('alamat'))}
                    {field('rt', s.rt, input('rt', { inputMode: 'numeric' }))}
                    {field('rw', s.rw, input('rw', { inputMode: 'numeric' }))}
                    {field('kode_pos', s.kodePos, input('kode_pos', { inputMode: 'numeric' }))}
                    {field(
                        'provinsi',
                        s.provinsi,
                        <select
                            value={nilai.provinsi ?? ''}
                            onChange={(e) => void pilihProvinsi(e.target.value)}
                            className={inputCls}
                        >
                            <option value="">{s.pilih}</option>
                            {pilihan.provinsi.map((w) => (
                                <option key={w.code} value={w.code}>
                                    {w.name}
                                </option>
                            ))}
                        </select>,
                    )}
                    {field(
                        'kabupaten',
                        s.kabupaten,
                        <select
                            value={nilai.kabupaten ?? ''}
                            onChange={(e) => void pilihKabupaten(e.target.value)}
                            className={inputCls}
                        >
                            <option value="">{s.pilih}</option>
                            {kabupatenList.map((w) => (
                                <option key={w.code} value={w.code}>
                                    {w.name}
                                </option>
                            ))}
                        </select>,
                    )}
                    {field(
                        'kecamatan',
                        s.kecamatan,
                        <select
                            value={nilai.kecamatan ?? ''}
                            onChange={(e) => void pilihKecamatan(e.target.value)}
                            className={inputCls}
                        >
                            <option value="">{s.pilih}</option>
                            {kecamatanList.map((w) => (
                                <option key={w.code} value={w.code}>
                                    {w.name}
                                </option>
                            ))}
                        </select>,
                    )}
                    {field(
                        'desa',
                        s.desa,
                        <select
                            value={nilai.desa ?? ''}
                            onChange={(e) => ubah('desa', e.target.value)}
                            className={inputCls}
                        >
                            <option value="">{s.pilih}</option>
                            {desaList.map((w) => (
                                <option key={w.code} value={w.code}>
                                    {w.name}
                                </option>
                            ))}
                        </select>,
                    )}
                    {field(
                        jenis === 'dokter' ? 'foto' : 'profile',
                        s.foto,
                        <input
                            type="file"
                            accept="image/*"
                            onChange={(e) => setFoto(e.target.files?.[0] ?? null)}
                            className={inputCls}
                        />,
                    )}
                </div>
                <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                    <button type="button" className={btnSecondary} onClick={onTutup}>
                        {s.batal}
                    </button>
                    <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
        </div>
    );
}

interface BarisPendidikan {
    jenjang: string;
    institusi: string;
    tahun_lulus: string;
    nomor_ijazah: string;
    berkas: File | null;
}

interface BarisPelatihan {
    nama_pelatihan: string;
    penyelenggara: string;
    tanggal_mulai: string;
    tanggal_selesai: string;
    nomor_sertifikat: string;
    berkas: File | null;
}

const pendidikanKosong = (): BarisPendidikan => ({
    jenjang: '',
    institusi: '',
    tahun_lulus: '',
    nomor_ijazah: '',
    berkas: null,
});

const pelatihanKosong = (): BarisPelatihan => ({
    nama_pelatihan: '',
    penyelenggara: '',
    tanggal_mulai: '',
    tanggal_selesai: '',
    nomor_sertifikat: '',
    berkas: null,
});

interface BarisLisensiForm {
    jenis: string;
    nomor: string;
    penerbit: string;
    mulai: string;
    berakhir: string;
    catatan: string;
}

const JENIS_LISENSI = ['str', 'sip', 'sp', 'sik'];

const lisensiKosong = (): BarisLisensiForm => ({
    jenis: 'str',
    nomor: '',
    penerbit: '',
    mulai: '',
    berakhir: '',
    catatan: '',
});

/** Modal verifikasi dokter/perawat: tambah riwayat pendidikan dan pelatihan, lalu terverifikasi. Dokter juga mencatat lisensinya di sini. */
export function ModalVerifikasiPegawai({
    jenis,
    pegawai,
    onTutup,
}: {
    jenis: 'dokter' | 'perawat';
    pegawai: BarisPegawai;
    onTutup: () => void;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [pendidikans, setPendidikans] = useState<BarisPendidikan[]>([pendidikanKosong()]);
    const [pelatihans, setPelatihans] = useState<BarisPelatihan[]>([pelatihanKosong()]);
    const [lisensis, setLisensis] = useState<BarisLisensiForm[]>([lisensiKosong()]);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [galatLisensi, setGalatLisensi] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const ubahPendidikan = (i: number, kunci: keyof BarisPendidikan, v: string | File | null) =>
        setPendidikans((lama) => lama.map((b, j) => (j === i ? { ...b, [kunci]: v } : b)));
    const ubahPelatihan = (i: number, kunci: keyof BarisPelatihan, v: string | File | null) =>
        setPelatihans((lama) => lama.map((b, j) => (j === i ? { ...b, [kunci]: v } : b)));
    const ubahLisensi = (i: number, kunci: keyof BarisLisensiForm, v: string) =>
        setLisensis((lama) => lama.map((b, j) => (j === i ? { ...b, [kunci]: v } : b)));

    // Lisensi dokter dicatat sesudah verifikasi berhasil, satu per satu; modal tutup bila semua lolos.
    const kirimLisensi = (
        daftar: {
            dokter_id: number;
            jenis: string;
            nomor: string;
            penerbit: string | null;
            mulai: string | null;
            berakhir: string | null;
            catatan: string | null;
        }[],
        indeks: number,
    ) => {
        if (indeks >= daftar.length) {
            onTutup();
            return;
        }
        router.post('/sdm/lisensi', daftar[indeks], {
            preserveScroll: true,
            onSuccess: () => kirimLisensi(daftar, indeks + 1),
            onError: (e) => {
                setGalatLisensi(e);
                setMengirim(false);
            },
        });
    };

    const simpan = () => {
        const data = new FormData();
        data.append(jenis === 'dokter' ? 'dokter_id' : 'perawat_id', String(pegawai.id));
        pendidikans
            .filter((b) => b.jenjang.trim())
            .forEach((b, i) => {
                data.append(`pendidikans[${i}][jenjang]`, b.jenjang);
                data.append(`pendidikans[${i}][institusi]`, b.institusi);
                data.append(`pendidikans[${i}][tahun_lulus]`, b.tahun_lulus);
                data.append(`pendidikans[${i}][nomor_ijazah]`, b.nomor_ijazah);
                if (b.berkas) data.append(`pendidikans[${i}][file_ijazah]`, b.berkas);
            });
        pelatihans
            .filter((b) => b.nama_pelatihan.trim())
            .forEach((b, i) => {
                data.append(`pelatihans[${i}][nama_pelatihan]`, b.nama_pelatihan);
                data.append(`pelatihans[${i}][penyelenggara]`, b.penyelenggara);
                data.append(`pelatihans[${i}][tanggal_mulai]`, b.tanggal_mulai);
                data.append(`pelatihans[${i}][tanggal_selesai]`, b.tanggal_selesai);
                data.append(`pelatihans[${i}][nomor_sertifikat]`, b.nomor_sertifikat);
                if (b.berkas) data.append(`pelatihans[${i}][file_sertifikat]`, b.berkas);
            });
        const daftarLisensi =
            jenis === 'dokter'
                ? lisensis
                      .filter((b) => b.nomor.trim())
                      .map((b) => ({
                          dokter_id: pegawai.id,
                          jenis: b.jenis,
                          nomor: b.nomor,
                          penerbit: b.penerbit || null,
                          mulai: b.mulai || null,
                          berakhir: b.berakhir || null,
                          catatan: b.catatan || null,
                      }))
                : [];
        setMengirim(true);
        setGalat({});
        setGalatLisensi({});
        router.post(jenis === 'dokter' ? '/sdm/dokter/verifikasi' : '/sdm/perawat/verifikasi', data, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                if (daftarLisensi.length > 0) kirimLisensi(daftarLisensi, 0);
                else onTutup();
            },
            onError: (e) => setGalat(e),
            onFinish: () => {
                if (daftarLisensi.length === 0) setMengirim(false);
            },
        });
    };

    const galatBaris = (awalan: string) => {
        const pesan = Object.entries(galat)
            .filter(([k]) => k.startsWith(awalan))
            .map(([, v]) => v)
            .join(' ');
        return pesan || undefined;
    };

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
            onMouseDown={(e) => {
                if (e.target === e.currentTarget) onTutup();
            }}
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label={`${s.verifikasi} ${pegawai.nama}`}
                className="flex max-h-[calc(100vh-2rem)] w-full max-w-3xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
            >
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h2 className="font-semibold">
                        {s.verifikasi} — {pegawai.nama}
                    </h2>
                    <button
                        type="button"
                        onClick={onTutup}
                        aria-label={s.tutup}
                        className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                    </button>
                </div>
                <div className="space-y-6 overflow-y-auto px-5 py-4">
                    <section>
                        <div className="mb-2 flex items-center justify-between">
                            <h3 className="text-sm font-semibold">{s.riwayatPendidikan}</h3>
                            <button
                                type="button"
                                className={btnSecondary}
                                onClick={() => setPendidikans((lama) => [...lama, pendidikanKosong()])}
                            >
                                <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahBaris}
                            </button>
                        </div>
                        {galatBaris('pendidikans') ? (
                            <p className="mb-2 text-xs font-medium text-red-700">{galatBaris('pendidikans')}</p>
                        ) : null}
                        <div className="space-y-3">
                            {pendidikans.map((b, i) => (
                                <div
                                    key={i}
                                    className="grid gap-3 rounded-lg border border-stone-200 p-3 sm:grid-cols-2 dark:border-stone-700"
                                >
                                    <Field label={`${s.jenjang} *`}>
                                        <input
                                            value={b.jenjang}
                                            onChange={(e) => ubahPendidikan(i, 'jenjang', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.institusi}>
                                        <input
                                            value={b.institusi}
                                            onChange={(e) => ubahPendidikan(i, 'institusi', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.tahunLulus}>
                                        <input
                                            value={b.tahun_lulus}
                                            onChange={(e) => ubahPendidikan(i, 'tahun_lulus', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.nomorIjazah}>
                                        <input
                                            value={b.nomor_ijazah}
                                            onChange={(e) => ubahPendidikan(i, 'nomor_ijazah', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.berkas}>
                                        <input
                                            type="file"
                                            accept=".pdf,image/*"
                                            onChange={(e) => ubahPendidikan(i, 'berkas', e.target.files?.[0] ?? null)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <div className="flex items-end justify-end">
                                        <button
                                            type="button"
                                            className="rounded-md p-2 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
                                            aria-label={s.hapus}
                                            onClick={() =>
                                                setPendidikans((lama) =>
                                                    lama.length > 1 ? lama.filter((_, j) => j !== i) : lama,
                                                )
                                            }
                                        >
                                            <i className="fa-solid fa-trash" aria-hidden="true" />
                                        </button>
                                    </div>
                                </div>
                            ))}
                        </div>
                    </section>
                    <section>
                        <div className="mb-2 flex items-center justify-between">
                            <h3 className="text-sm font-semibold">{s.riwayatPelatihan}</h3>
                            <button
                                type="button"
                                className={btnSecondary}
                                onClick={() => setPelatihans((lama) => [...lama, pelatihanKosong()])}
                            >
                                <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahBaris}
                            </button>
                        </div>
                        {galatBaris('pelatihans') ? (
                            <p className="mb-2 text-xs font-medium text-red-700">{galatBaris('pelatihans')}</p>
                        ) : null}
                        <div className="space-y-3">
                            {pelatihans.map((b, i) => (
                                <div
                                    key={i}
                                    className="grid gap-3 rounded-lg border border-stone-200 p-3 sm:grid-cols-2 dark:border-stone-700"
                                >
                                    <Field label={`${s.namaPelatihan} *`}>
                                        <input
                                            value={b.nama_pelatihan}
                                            onChange={(e) => ubahPelatihan(i, 'nama_pelatihan', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.penyelenggara}>
                                        <input
                                            value={b.penyelenggara}
                                            onChange={(e) => ubahPelatihan(i, 'penyelenggara', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.tanggalMulai}>
                                        <input
                                            type="date"
                                            value={b.tanggal_mulai}
                                            onChange={(e) => ubahPelatihan(i, 'tanggal_mulai', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.tanggalSelesai}>
                                        <input
                                            type="date"
                                            value={b.tanggal_selesai}
                                            onChange={(e) => ubahPelatihan(i, 'tanggal_selesai', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.nomorSertifikat}>
                                        <input
                                            value={b.nomor_sertifikat}
                                            onChange={(e) => ubahPelatihan(i, 'nomor_sertifikat', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.berkas}>
                                        <input
                                            type="file"
                                            accept=".pdf,image/*"
                                            onChange={(e) => ubahPelatihan(i, 'berkas', e.target.files?.[0] ?? null)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <div className="flex items-end justify-end sm:col-span-2">
                                        <button
                                            type="button"
                                            className="rounded-md p-2 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
                                            aria-label={s.hapus}
                                            onClick={() =>
                                                setPelatihans((lama) =>
                                                    lama.length > 1 ? lama.filter((_, j) => j !== i) : lama,
                                                )
                                            }
                                        >
                                            <i className="fa-solid fa-trash" aria-hidden="true" />
                                        </button>
                                    </div>
                                </div>
                            ))}
                        </div>
                    </section>
                    {jenis === 'dokter' ? (
                        <section>
                            <div className="mb-2 flex items-center justify-between">
                                <h3 className="text-sm font-semibold">{s.lisensi}</h3>
                                <button
                                    type="button"
                                    className={btnSecondary}
                                    onClick={() => setLisensis((lama) => [...lama, lisensiKosong()])}
                                >
                                    <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahBaris}
                                </button>
                            </div>
                            {Object.values(galatLisensi).join(' ') ? (
                                <p className="mb-2 text-xs font-medium text-red-700">
                                    {Object.values(galatLisensi).join(' ')}
                                </p>
                            ) : null}
                            <div className="space-y-3">
                                {lisensis.map((b, i) => (
                                    <div
                                        key={i}
                                        className="grid gap-3 rounded-lg border border-stone-200 p-3 sm:grid-cols-2 dark:border-stone-700"
                                    >
                                        <Field label={s.jenisLisensi} error={galatLisensi.jenis}>
                                            <select
                                                value={b.jenis}
                                                onChange={(e) => ubahLisensi(i, 'jenis', e.target.value)}
                                                className={inputCls}
                                            >
                                                {JENIS_LISENSI.map((j) => (
                                                    <option key={j} value={j}>
                                                        {j.toUpperCase()}
                                                    </option>
                                                ))}
                                            </select>
                                        </Field>
                                        <Field label={`${s.nomorLisensi} *`} error={galatLisensi.nomor}>
                                            <input
                                                value={b.nomor}
                                                onChange={(e) => ubahLisensi(i, 'nomor', e.target.value)}
                                                maxLength={100}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={s.penerbit} error={galatLisensi.penerbit}>
                                            <input
                                                value={b.penerbit}
                                                onChange={(e) => ubahLisensi(i, 'penerbit', e.target.value)}
                                                maxLength={100}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={s.tanggalMulai} error={galatLisensi.mulai}>
                                            <input
                                                type="date"
                                                value={b.mulai}
                                                onChange={(e) => ubahLisensi(i, 'mulai', e.target.value)}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={s.berlakuSampai} error={galatLisensi.berakhir}>
                                            <input
                                                type="date"
                                                value={b.berakhir}
                                                onChange={(e) => ubahLisensi(i, 'berakhir', e.target.value)}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={s.catatan} error={galatLisensi.catatan}>
                                            <input
                                                value={b.catatan}
                                                onChange={(e) => ubahLisensi(i, 'catatan', e.target.value)}
                                                maxLength={500}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <div className="flex items-end justify-end sm:col-span-2">
                                            <button
                                                type="button"
                                                className="rounded-md p-2 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
                                                aria-label={s.hapus}
                                                onClick={() =>
                                                    setLisensis((lama) =>
                                                        lama.length > 1 ? lama.filter((_, j) => j !== i) : lama,
                                                    )
                                                }
                                            >
                                                <i className="fa-solid fa-trash" aria-hidden="true" />
                                            </button>
                                        </div>
                                    </div>
                                ))}
                            </div>
                        </section>
                    ) : null}
                </div>
                <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                    <button type="button" className={btnSecondary} onClick={onTutup}>
                        {s.batal}
                    </button>
                    <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                        {mengirim ? s.menyimpan : s.simpanVerifikasi}
                    </button>
                </div>
            </div>
        </div>
    );
}

interface RentangJadwal {
    jam_mulai: string;
    jam_selesai: string;
    kuota: string;
}

interface HariJadwal {
    hari: string;
    rentang: RentangJadwal[];
}

const NAMA_HARI_TANGGAL = ['Minggu', 'Senin', 'Selasa', 'Rabu', 'Kamis', 'Jumat', 'Sabtu'];

/** Modal jadwal praktik dokter: kalender bulan ala Google Calendar; klik tanggal untuk
 * mengatur satu atau beberapa rentang jam pada hari itu (berlaku mingguan berulang),
 * salin jadwal ke hari lain, dan jadwal bentrok ditolak. */
export function ModalJadwalDokter({
    dokter,
    onTutup,
    onSukses,
}: {
    dokter: BarisPegawai;
    onTutup: () => void;
    onSukses?: (pesan: string) => void;
}) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';

    // Satu-satunya scroll adalah badan modal; halaman di belakang dikunci saat terbuka.
    useEffect(() => {
        const lama = document.body.style.overflow;
        document.body.style.overflow = 'hidden';
        return () => {
            document.body.style.overflow = lama;
        };
    }, []);

    const [jadwal, setJadwal] = useState<HariJadwal[]>(() =>
        HARI.map((hari) => ({
            hari,
            rentang: dokter.jadwals
                .filter((j) => j.hari.toLowerCase() === hari.toLowerCase() && j.aktif)
                .map((j) => ({
                    jam_mulai: j.jam_mulai?.slice(0, 5) ?? '',
                    jam_selesai: j.jam_selesai?.slice(0, 5) ?? '',
                    kuota: String(j.kuota),
                }))
                .sort((a, b) => a.jam_mulai.localeCompare(b.jam_mulai)),
        })),
    );
    const [potretAwal] = useState(() => JSON.stringify(jadwal));
    const [konfirmasiKeluar, setKonfirmasiKeluar] = useState(false);
    const [galatSimpan, setGalatSimpan] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [bulan, setBulan] = useState(() => {
        const d = new Date();
        return new Date(d.getFullYear(), d.getMonth(), 1);
    });
    const [tanggalDipilih, setTanggalDipilih] = useState<Date>(() => new Date());
    const [salinKe, setSalinKe] = useState<string[]>([]);

    const hariDipilih = NAMA_HARI_TANGGAL[tanggalDipilih.getDay()];
    const indeksDipilih = Math.max(
        0,
        jadwal.findIndex((j) => j.hari === hariDipilih),
    );
    const hariTerpilih = jadwal[indeksDipilih];

    const ubahHari = (perbaiki: (h: HariJadwal) => HariJadwal) => {
        setGalatSimpan('');
        setJadwal((lama) => lama.map((h, i) => (i === indeksDipilih ? perbaiki(h) : h)));
    };

    const ubahRentang = (ri: number, kunci: keyof RentangJadwal, v: string) =>
        ubahHari((h) => ({
            ...h,
            rentang: h.rentang.map((r, j) => (j === ri ? { ...r, [kunci]: v } : r)),
        }));

    const tambahRentang = () =>
        ubahHari((h) => ({
            ...h,
            rentang: [...h.rentang, { jam_mulai: '', jam_selesai: '', kuota: '0' }],
        }));

    const hapusRentang = (ri: number) => ubahHari((h) => ({ ...h, rentang: h.rentang.filter((_, j) => j !== ri) }));

    const terapkanSalinan = () => {
        if (!hariTerpilih || salinKe.length === 0) return;
        const sumber = hariTerpilih.rentang.map((r) => ({ ...r }));
        setJadwal((lama) =>
            lama.map((h) => (salinKe.includes(h.hari) ? { ...h, rentang: sumber.map((r) => ({ ...r })) } : h)),
        );
        setSalinKe([]);
    };

    const galatHari = (h: HariJadwal): string | null => {
        for (const r of h.rentang) {
            if ((r.jam_mulai && !r.jam_selesai) || (!r.jam_mulai && r.jam_selesai)) {
                return isi(s.jamSelesaiHarusLebih, { hari: h.hari });
            }
        }
        const valid = h.rentang.filter((r) => r.jam_mulai && r.jam_selesai);
        for (const r of valid) {
            if (r.jam_selesai <= r.jam_mulai) return isi(s.jamSelesaiHarusLebih, { hari: h.hari });
        }
        const urut = [...valid].sort((a, b) => a.jam_mulai.localeCompare(b.jam_mulai));
        for (let i = 1; i < urut.length; i++) {
            if (urut[i].jam_mulai < urut[i - 1].jam_selesai) {
                return isi(s.jadwalBentrok, { hari: h.hari });
            }
        }
        return null;
    };
    const galatJadwal = jadwal.map(galatHari).find((g) => g !== null) ?? null;
    const pesanGalat = galatSimpan || galatJadwal;

    const kotor = JSON.stringify(jadwal) !== potretAwal;
    const mintaTutup = () => {
        if (kotor) {
            setKonfirmasiKeluar(true);
        } else {
            onTutup();
        }
    };

    useEffect(() => {
        const onKey = (e: KeyboardEvent) => {
            if (e.key !== 'Escape') return;
            if (konfirmasiKeluar) {
                setKonfirmasiKeluar(false);
            } else {
                mintaTutup();
            }
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    });

    const simpan = async () => {
        if (galatJadwal) return;
        setGalatSimpan('');
        setMengirim(true);
        const items = jadwal.flatMap((h) => {
            const terisi = h.rentang.filter((r) => r.jam_mulai || r.jam_selesai);
            return terisi.length > 0
                ? terisi.map((r) => ({
                      hari: h.hari,
                      jam_mulai: r.jam_mulai || null,
                      jam_selesai: r.jam_selesai || null,
                      kuota: Number(r.kuota) || 0,
                      aktif: true,
                  }))
                : [{ hari: h.hari, jam_mulai: null, jam_selesai: null, kuota: 0, aktif: false }];
        });
        try {
            const balasan = await kirimJson<{ message?: string }>('/sdm/dokter/jadwal', {
                dokter_id: dokter.id,
                items,
            });
            router.reload();
            onSukses?.(balasan.message ?? '');
            onTutup();
        } catch (e) {
            setGalatSimpan(e instanceof GalatApi ? e.message : s.galatMuat);
        } finally {
            setMengirim(false);
        }
    };

    const tombolBulan =
        'inline-flex size-8 cursor-pointer items-center justify-center rounded-md border border-stone-300 bg-white text-xs font-medium text-stone-600 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700';

    const selPertama = new Date(bulan.getFullYear(), bulan.getMonth(), 1);
    const mulaiGrid = new Date(selPertama);
    mulaiGrid.setDate(1 - selPertama.getDay());
    const selHari = Array.from({ length: 42 }, (_, i) => {
        const d = new Date(mulaiGrid);
        d.setDate(mulaiGrid.getDate() + i);
        return d;
    });
    const labelBulan = bulan.toLocaleDateString(locale, { month: 'long', year: 'numeric' });
    const geserBulan = (n: number) => setBulan(new Date(bulan.getFullYear(), bulan.getMonth() + n, 1));

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
            onMouseDown={(e) => {
                if (e.target === e.currentTarget) mintaTutup();
            }}
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label={`${s.jadwalPraktik} ${dokter.nama}`}
                className="flex max-h-[calc(100vh-2rem)] w-full max-w-6xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
            >
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h2 className="font-semibold">
                        {s.jadwalPraktik} — {dokter.nama}
                    </h2>
                    <button
                        type="button"
                        onClick={mintaTutup}
                        aria-label={s.tutup}
                        className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                    </button>
                </div>
                <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-hidden px-5 py-4 lg:flex-row">
                    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
                        <div className="mb-3 flex flex-wrap items-center gap-2">
                            <button
                                type="button"
                                className={tombolBulan}
                                onClick={() => geserBulan(-1)}
                                aria-label={s.sebelumnya}
                                title={s.sebelumnya}
                            >
                                <i className="fa-solid fa-chevron-left" aria-hidden="true" />
                            </button>
                            <button
                                type="button"
                                className={btnSecondary}
                                onClick={() => {
                                    const sekarang = new Date();
                                    setBulan(new Date(sekarang.getFullYear(), sekarang.getMonth(), 1));
                                    setTanggalDipilih(new Date(sekarang));
                                }}
                            >
                                {s.hariIni}
                            </button>
                            <button
                                type="button"
                                className={tombolBulan}
                                onClick={() => geserBulan(1)}
                                aria-label={s.berikutnya}
                                title={s.berikutnya}
                            >
                                <i className="fa-solid fa-chevron-right" aria-hidden="true" />
                            </button>
                            <p className="ml-2 text-sm font-semibold capitalize">{labelBulan}</p>
                        </div>

                        <div className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-stone-200 dark:border-stone-800">
                            <div className="grid shrink-0 grid-cols-7 border-b border-stone-200 bg-stone-50/60 px-1 pt-2.5 pb-1.5 dark:border-stone-800 dark:bg-stone-800/40">
                                {NAMA_HARI_TANGGAL.map((n) => (
                                    <p
                                        key={n}
                                        className="text-center text-[11px] font-semibold tracking-wide text-stone-500 uppercase"
                                    >
                                        {n.slice(0, 3)}
                                    </p>
                                ))}
                            </div>

                            <div className="min-h-0 flex-1 overflow-y-auto">
                                <div className="grid h-full min-h-[34rem] grid-cols-7 grid-rows-[repeat(6,minmax(5.5rem,1fr))]">
                                    {selHari.map((tgl, i) => {
                                        const namaHari = NAMA_HARI_TANGGAL[tgl.getDay()];
                                        const rentang = jadwal.find((j) => j.hari === namaHari)?.rentang ?? [];
                                        const bulanLain = tgl.getMonth() !== bulan.getMonth();
                                        const samaHariIni = tgl.toDateString() === new Date().toDateString();
                                        const samaDipilih = tgl.toDateString() === tanggalDipilih.toDateString();
                                        return (
                                            <button
                                                key={i}
                                                type="button"
                                                onClick={() => setTanggalDipilih(new Date(tgl))}
                                                className={`flex cursor-pointer flex-col items-stretch gap-1 overflow-hidden border-b border-l border-stone-100 px-1.5 py-1.5 text-left align-top transition-colors [&:nth-child(7n+1)]:border-l-0 dark:border-stone-800 ${
                                                    samaDipilih
                                                        ? 'bg-teal-50 dark:bg-teal-950/30'
                                                        : 'hover:bg-stone-50 dark:hover:bg-stone-800/50'
                                                } ${bulanLain ? 'opacity-40' : ''}`}
                                            >
                                                <span
                                                    className={`flex size-7 items-center justify-center rounded-full text-sm font-semibold ${
                                                        samaHariIni
                                                            ? 'bg-teal-600 text-white'
                                                            : 'text-stone-700 dark:text-stone-200'
                                                    }`}
                                                >
                                                    {tgl.getDate()}
                                                </span>
                                                {rentang.slice(0, 2).map((r, ri) => (
                                                    <span
                                                        key={ri}
                                                        className="truncate rounded bg-teal-600 px-1.5 py-0.5 text-[10px] font-medium text-white"
                                                    >
                                                        {r.jam_mulai || '--:--'}–{r.jam_selesai || '--:--'}
                                                    </span>
                                                ))}
                                                {rentang.length > 2 ? (
                                                    <span className="px-1 text-[10px] font-medium text-teal-700 dark:text-teal-300">
                                                        +{rentang.length - 2} {s.lainnya}
                                                    </span>
                                                ) : null}
                                                {rentang.length === 0 ? (
                                                    <span className="px-1 text-[10px] font-medium tracking-wide text-stone-400 uppercase">
                                                        {s.libur}
                                                    </span>
                                                ) : null}
                                            </button>
                                        );
                                    })}
                                </div>
                            </div>
                        </div>
                    </div>

                    {hariTerpilih ? (
                        <aside className="flex max-h-[45vh] w-full shrink-0 flex-col lg:max-h-full lg:min-h-0 lg:w-96">
                            <div className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-stone-200 dark:border-stone-800">
                                <div className="shrink-0 px-4 pt-4">
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <p className="font-semibold">
                                            {hariDipilih} ·{' '}
                                            {tanggalDipilih.toLocaleDateString(locale, {
                                                day: 'numeric',
                                                month: 'long',
                                                year: 'numeric',
                                            })}
                                        </p>
                                        <button type="button" className={btnSecondary} onClick={tambahRentang}>
                                            <i className="fa-solid fa-plus" aria-hidden="true" />
                                            {s.tambahJadwal}
                                        </button>
                                    </div>
                                    <p className="mt-1 text-xs text-stone-500">{s.jadwalBerulang}</p>

                                    {pesanGalat ? (
                                        <p className="mt-3 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                                            <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                                            {pesanGalat}
                                        </p>
                                    ) : null}
                                </div>

                                <div className="min-h-0 flex-1 space-y-1.5 overflow-y-auto px-4 py-3">
                                    {hariTerpilih.rentang.length > 0 ? (
                                        <div className="grid grid-cols-[1.25rem_1fr_1fr_3.25rem_2rem] items-end gap-1.5 px-0.5">
                                            <span />
                                            <p className="text-[11px] font-semibold text-stone-500">{s.jamMulai}</p>
                                            <p className="text-[11px] font-semibold text-stone-500">{s.jamSelesai}</p>
                                            <p className="text-[11px] font-semibold text-stone-500">{s.kuota}</p>
                                            <span />
                                        </div>
                                    ) : null}
                                    {hariTerpilih.rentang.map((r, ri) => (
                                        <div
                                            key={ri}
                                            className="grid grid-cols-[1.25rem_1fr_1fr_3.25rem_2rem] items-center gap-1.5"
                                        >
                                            <span className="text-center text-xs font-semibold text-stone-400">
                                                {ri + 1}
                                            </span>
                                            <input
                                                type="time"
                                                value={r.jam_mulai}
                                                aria-label={`${s.jamMulai} ${ri + 1}`}
                                                onChange={(e) => ubahRentang(ri, 'jam_mulai', e.target.value)}
                                                className={inputCls}
                                            />
                                            <input
                                                type="time"
                                                value={r.jam_selesai}
                                                aria-label={`${s.jamSelesai} ${ri + 1}`}
                                                onChange={(e) => ubahRentang(ri, 'jam_selesai', e.target.value)}
                                                className={inputCls}
                                            />
                                            <input
                                                type="number"
                                                min={0}
                                                value={r.kuota}
                                                aria-label={`${s.kuota} ${ri + 1}`}
                                                onChange={(e) => ubahRentang(ri, 'kuota', e.target.value)}
                                                className={inputCls}
                                            />
                                            <button
                                                type="button"
                                                onClick={() => hapusRentang(ri)}
                                                aria-label={s.hapus}
                                                title={s.hapus}
                                                className="inline-flex size-8 cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 text-xs text-red-700 transition-colors hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70"
                                            >
                                                <i className="fa-solid fa-trash" aria-hidden="true" />
                                            </button>
                                        </div>
                                    ))}
                                    {hariTerpilih.rentang.length === 0 ? (
                                        <p className="flex items-center gap-2 text-sm text-stone-500">
                                            <i className="fa-solid fa-moon" aria-hidden="true" />
                                            {s.libur}
                                        </p>
                                    ) : null}
                                </div>

                                <div className="shrink-0 border-t border-stone-100 px-4 py-3 dark:border-stone-800">
                                    <p className="flex items-center gap-2 text-sm font-semibold">
                                        <i className="fa-solid fa-copy text-teal-600" aria-hidden="true" />
                                        {s.salinJadwal}
                                    </p>
                                    <div className="mt-2 grid grid-cols-3 gap-1.5">
                                        {jadwal
                                            .filter((j) => j.hari !== hariDipilih)
                                            .map((j) => (
                                                <button
                                                    key={j.hari}
                                                    type="button"
                                                    onClick={() =>
                                                        setSalinKe((lama) =>
                                                            lama.includes(j.hari)
                                                                ? lama.filter((x) => x !== j.hari)
                                                                : [...lama, j.hari],
                                                        )
                                                    }
                                                    className={`cursor-pointer rounded-full px-2.5 py-1.5 text-center text-xs font-medium transition-colors ${
                                                        salinKe.includes(j.hari)
                                                            ? 'bg-teal-600 text-white'
                                                            : 'border border-stone-300 text-stone-600 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-300 dark:hover:bg-stone-800'
                                                    }`}
                                                >
                                                    {j.hari}
                                                </button>
                                            ))}
                                    </div>
                                    <button
                                        type="button"
                                        className={`${btnSecondary} mt-2 w-full justify-center`}
                                        disabled={salinKe.length === 0 || hariTerpilih.rentang.length === 0}
                                        onClick={terapkanSalinan}
                                    >
                                        {s.terapkanSalinan}
                                    </button>
                                </div>
                            </div>
                        </aside>
                    ) : null}
                </div>
                <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                    <button type="button" className={btnSecondary} onClick={mintaTutup}>
                        {s.batal}
                    </button>
                    <button
                        type="button"
                        className={btnPrimary}
                        onClick={() => void simpan()}
                        disabled={mengirim || Boolean(galatJadwal)}
                    >
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>

            {konfirmasiKeluar ? (
                <div
                    className="fixed inset-0 z-[60] flex items-center justify-center bg-black/50 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setKonfirmasiKeluar(false);
                    }}
                >
                    <div
                        role="alertdialog"
                        aria-modal="true"
                        aria-label={s.perubahanBelumSimpan}
                        className="w-full max-w-md overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="px-5 py-5 text-center">
                            <span className="mx-auto flex size-12 items-center justify-center rounded-full bg-amber-50 text-amber-600 dark:bg-amber-950/40 dark:text-amber-300">
                                <i className="fa-solid fa-triangle-exclamation text-xl" aria-hidden="true" />
                            </span>
                            <h3 className="mt-3 font-semibold">{s.perubahanBelumSimpan}</h3>
                            <p className="mt-1.5 text-sm text-stone-600 dark:text-stone-300">{s.keluarPertanyaan}</p>
                        </div>
                        <div className="flex flex-wrap items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setKonfirmasiKeluar(false)}>
                                {s.batal}
                            </button>
                            <button
                                type="button"
                                className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-red-200 bg-red-50 px-3.5 py-2 text-sm font-medium text-red-700 shadow-sm transition-colors hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70"
                                onClick={onTutup}
                            >
                                {s.keluarTanpaSimpan}
                            </button>
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={mengirim || Boolean(galatJadwal)}
                                onClick={() => {
                                    setKonfirmasiKeluar(false);
                                    void simpan();
                                }}
                            >
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </div>
    );
}

const kelasTombolAksi =
    'inline-flex size-8 items-center justify-center rounded-md border border-stone-300 bg-white text-xs font-medium text-stone-600 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700';

interface AksesStaffData {
    akun: { id: number; name: string; username: string | null; email: string } | null;
    posker: string | null;
    peran: string[];
    izin_dasar: string[];
    izin_efektif: string[];
    semua_izin: string[];
    pesan?: string;
}

const URUTAN_AKSI = ['view', 'create', 'update', 'delete'];

function urutanAksi(nama: string): number {
    const aksi = nama.split('.')[1] ?? '';
    const indeks = URUTAN_AKSI.indexOf(aksi);
    return indeks < 0 ? 99 : indeks;
}

function kelompokIzin(semua: string[]): { domain: string; daftar: string[] }[] {
    const grup = new Map<string, string[]>();
    for (const nama of semua) {
        const domain = nama.split('.')[0] ?? nama;
        grup.set(domain, [...(grup.get(domain) ?? []), nama]);
    }
    return [...grup.entries()]
        .sort(([a], [b]) => a.localeCompare(b))
        .map(([domain, daftar]) => ({
            domain,
            daftar: daftar.sort((x, y) => urutanAksi(x) - urutanAksi(y) || x.localeCompare(y)),
        }));
}

/** Modal atur akses staff: centang izin per domain yang boleh dibuka/diubah akun staffnya. */
export function ModalAksesStaff({
    staff,
    onTutup,
    onSukses,
}: {
    staff: BarisPegawai;
    onTutup: () => void;
    onSukses: () => void;
}) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const [data, setData] = useState<AksesStaffData | null>(null);
    const [centang, setCentang] = useState<ReadonlySet<string>>(new Set());
    const [cari, setCari] = useState('');
    const [galat, setGalat] = useState('');
    const [menyimpan, setMenyimpan] = useState(false);

    useEffect(() => {
        ambilJson<AksesStaffData>(`/sdm/staff/${staff.id}/akses`)
            .then((d) => {
                setData(d);
                setCentang(new Set(d.izin_efektif));
                if (d.pesan) setGalat(d.pesan);
            })
            .catch((e: unknown) => setGalat(e instanceof Error ? e.message : 'Permintaan gagal.'));
    }, [staff.id]);

    const alih = (nama: string, v: boolean) =>
        setCentang((lama) => {
            const baru = new Set(lama);
            if (v) baru.add(nama);
            else baru.delete(nama);
            return baru;
        });

    const aturDomain = (daftar: string[], v: boolean) =>
        setCentang((lama) => {
            const baru = new Set(lama);
            for (const nama of daftar) {
                if (v) baru.add(nama);
                else baru.delete(nama);
            }
            return baru;
        });

    const simpan = async () => {
        setMenyimpan(true);
        setGalat('');
        try {
            await kirimJson(`/sdm/staff/${staff.id}/akses`, { izin: [...centang] });
            onSukses();
        } catch (e) {
            if (e instanceof GalatApi) {
                const bidang = Object.values(e.bidang).flat().join(' ');
                setGalat(bidang || e.message);
            } else {
                setGalat('Permintaan gagal.');
            }
        } finally {
            setMenyimpan(false);
        }
    };

    const kata = cari.trim().toLowerCase();
    const grup = data
        ? kelompokIzin(data.semua_izin)
              .map(({ domain, daftar }) => ({
                  domain,
                  daftar: kata ? daftar.filter((n) => n.toLowerCase().includes(kata)) : daftar,
                  total: daftar.length,
              }))
              .filter((g) => g.daftar.length > 0)
        : [];

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
            onMouseDown={(e) => {
                if (e.target === e.currentTarget) onTutup();
            }}
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label={`${s.aturAkses} ${staff.nama}`}
                className="flex max-h-[calc(100vh-2rem)] w-full max-w-3xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
            >
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h2 className="font-semibold">
                        {s.aturAkses} — {staff.nama}
                    </h2>
                    <button
                        type="button"
                        onClick={onTutup}
                        aria-label={s.tutup}
                        className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                    </button>
                </div>
                <div className="space-y-4 overflow-y-auto px-5 py-4">
                    {!data ? (
                        <p className="text-sm text-stone-500">{s.memuat}</p>
                    ) : data.akun === null ? (
                        <p className="rounded-lg bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:bg-amber-950/40 dark:text-amber-200">
                            {s.belumAdaAkunStaff}
                        </p>
                    ) : (
                        <>
                            <div className="text-sm text-stone-600 dark:text-stone-300">
                                <p>
                                    <span className="font-medium">{s.namaUser}:</span> {data.akun.name}
                                    {data.akun.username ? (
                                        <span className="text-stone-500"> ({data.akun.username})</span>
                                    ) : null}{' '}
                                    · {data.akun.email}
                                </p>
                                <p className="mt-0.5">
                                    <span className="font-medium">{s.posker}:</span> {data.posker ?? '—'} ·{' '}
                                    <span className="font-medium">{s.peranLabel}:</span>{' '}
                                    {data.peran.length > 0 ? data.peran.join(', ') : '—'}
                                </p>
                            </div>
                            <input
                                value={cari}
                                onChange={(e) => setCari(e.target.value)}
                                placeholder={s.cariIzin}
                                aria-label={s.cariIzin}
                                className={inputCls}
                            />
                            {grup.map(({ domain, daftar, total }) => {
                                const terpilih = daftar.filter((n) => centang.has(n)).length;
                                return (
                                    <section key={domain}>
                                        <div className="mb-1.5 flex flex-wrap items-center gap-2">
                                            <h3 className="text-sm font-semibold capitalize">{domain}</h3>
                                            <span className="text-xs text-stone-500">
                                                {isi(s.izinTerpilih, { a: terpilih, b: total })}
                                            </span>
                                            <span className="ml-auto flex gap-1.5 text-xs">
                                                <button
                                                    type="button"
                                                    className="cursor-pointer font-medium text-teal-700 hover:underline dark:text-teal-300"
                                                    onClick={() => aturDomain(daftar, true)}
                                                >
                                                    {s.semua}
                                                </button>
                                                <button
                                                    type="button"
                                                    className="cursor-pointer font-medium text-stone-500 hover:underline"
                                                    onClick={() => aturDomain(daftar, false)}
                                                >
                                                    {s.bersih}
                                                </button>
                                            </span>
                                        </div>
                                        <div className="grid gap-x-4 gap-y-1.5 sm:grid-cols-2 lg:grid-cols-3">
                                            {daftar.map((nama) => (
                                                <label
                                                    key={nama}
                                                    className="flex cursor-pointer items-center gap-2 text-sm text-stone-700 dark:text-stone-200"
                                                >
                                                    <input
                                                        type="checkbox"
                                                        checked={centang.has(nama)}
                                                        onChange={(e) => alih(nama, e.target.checked)}
                                                        className="size-4 shrink-0 accent-teal-700"
                                                    />
                                                    <span className="font-mono text-xs break-all">{nama}</span>
                                                </label>
                                            ))}
                                        </div>
                                    </section>
                                );
                            })}
                        </>
                    )}
                    {galat ? <p className="text-xs font-medium text-red-700">{galat}</p> : null}
                </div>
                <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                    <button type="button" className={btnSecondary} onClick={onTutup}>
                        {s.batal}
                    </button>
                    <button
                        type="button"
                        className={btnPrimary}
                        onClick={simpan}
                        disabled={menyimpan || !data || data.akun === null}
                    >
                        {menyimpan ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
        </div>
    );
}

/** Halaman daftar pegawai bersama: statistik, pencarian, tabel, paginasi, CRUD. */
export function HalamanPegawai({
    jenis,
    endpoint,
    judul,
    data,
    pilihan,
    poli,
    kartu,
    bolehUbah,
}: {
    jenis: JenisPegawai;
    endpoint: string;
    judul: string;
    data: Paged<BarisPegawai>;
    pilihan: PilihanPegawai;
    poli?: Opsi[];
    kartu: KartuStatistikData[];
    bolehUbah: boolean;
}) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const locale = page.props.tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';
    const kueriAwal = new URLSearchParams(page.url.split('?')[1] ?? '');

    const [kataCari, setKataCari] = useState(kueriAwal.get('search') ?? '');
    const [perHalaman, setPerHalaman] = useState(Number(kueriAwal.get('per_page')) || 50);
    const timerCari = useRef<number | undefined>(undefined);
    const refCari = useRef<HTMLInputElement>(null);

    const [formTerbuka, setFormTerbuka] = useState(false);
    const [sunting, setSunting] = useState<BarisPegawai | null>(null);
    const [aksesStaff, setAksesStaff] = useState<BarisPegawai | null>(null);
    const [toastAkses, setToastAkses] = useState<{ pesan: string; kunci: number } | null>(null);
    const [verifikasiPegawai, setVerifikasiPegawai] = useState<BarisPegawai | null>(null);
    const [jadwalDokter, setJadwalDokter] = useState<BarisPegawai | null>(null);
    const [toastJadwal, setToastJadwal] = useState<{ pesan: string; kunci: number } | null>(null);
    const [hapusPegawai, setHapusPegawai] = useState<BarisPegawai | null>(null);

    const bukaSaringan = (cari: string, jumlah = perHalaman) => {
        const kueri: Record<string, string | number> = { page: 1 };
        if (cari.trim()) kueri.search = cari.trim();
        if (jumlah) kueri.per_page = jumlah;
        router.get(endpoint, kueri, { preserveState: true, preserveScroll: true, replace: true });
    };

    const urlHalaman = (halaman: number) => {
        const kueri = new URLSearchParams({ page: String(halaman) });
        if (kataCari.trim()) kueri.set('search', kataCari.trim());
        if (perHalaman) kueri.set('per_page', String(perHalaman));
        return `${endpoint}?${kueri.toString()}`;
    };

    const bukaTambah = () => {
        setSunting(null);
        setFormTerbuka(true);
    };

    const bukaUbah = (p: BarisPegawai) => {
        setSunting(p);
        setFormTerbuka(true);
    };

    const th = 'px-3 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
    const pakaiVerifikasi = jenis !== 'staff';
    const jumlahKolom = 5 + (jenis === 'dokter' ? 2 : 0) + (pakaiVerifikasi ? 1 : 0);

    return (
        <>
            {toastJadwal ? (
                <ToastLokal
                    pesan={toastJadwal.pesan}
                    jenis="sukses"
                    kunci={toastJadwal.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToastJadwal(null)}
                />
            ) : null}
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{judul}</h1>
                    <p className="mt-1 text-sm text-stone-500">{isi(s.jumlahData, { n: data.total })}</p>
                </div>
                {bolehUbah ? (
                    <button type="button" className={btnPrimary} onClick={bukaTambah}>
                        <i className="fa-solid fa-user-plus" aria-hidden="true" />
                        {s.tambah} {judul}
                    </button>
                ) : null}
            </div>

            <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                {kartu.map((k) => (
                    <KartuStatistik key={k.label} {...k} locale={locale} />
                ))}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        <input
                            ref={refCari}
                            value={kataCari}
                            onChange={(e) => {
                                const nilai = e.target.value;
                                setKataCari(nilai);
                                window.clearTimeout(timerCari.current);
                                timerCari.current = window.setTimeout(() => bukaSaringan(nilai), 300);
                            }}
                            placeholder={s.cariPegawai}
                            aria-label={s.cariPegawai}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem', paddingRight: kataCari ? '2rem' : undefined }}
                        />
                        {kataCari ? (
                            <button
                                type="button"
                                onClick={() => {
                                    window.clearTimeout(timerCari.current);
                                    setKataCari('');
                                    bukaSaringan('');
                                }}
                                aria-label={s.tutup}
                                title={s.tutup}
                                className="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer rounded p-0.5 text-stone-400 hover:text-stone-700 dark:hover:text-stone-200"
                            >
                                <i className="fa-solid fa-xmark" aria-hidden="true" />
                            </button>
                        ) : null}
                    </div>
                    <label className="flex items-center gap-2 text-xs font-medium whitespace-nowrap text-stone-500">
                        {s.barisPerHalaman}
                        <select
                            value={perHalaman}
                            onChange={(e) => {
                                const jumlah = Number(e.target.value);
                                setPerHalaman(jumlah);
                                bukaSaringan(kataCari, jumlah);
                            }}
                            aria-label={s.barisPerHalaman}
                            className={`${inputCls} w-auto`}
                        >
                            {[10, 25, 50, 100].map((n) => (
                                <option key={n} value={n}>
                                    {n}
                                </option>
                            ))}
                        </select>
                    </label>
                    <span className="ml-auto shrink-0 text-xs text-stone-500">
                        {isi(s.jumlahData, { n: data.total })}
                    </span>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        {jenis === 'dokter' ? (
                            <>
                                <col className="w-[18%]" />
                                <col className="w-[12%]" />
                                <col className="w-[11%]" />
                                <col className="w-[10%]" />
                                <col className="w-[10%]" />
                                <col className="w-[17%]" />
                                <col className="w-[12%]" />
                                <col className="w-[10%]" />
                            </>
                        ) : pakaiVerifikasi ? (
                            <>
                                <col className="w-[28%]" />
                                <col className="w-[18%]" />
                                <col className="w-[16%]" />
                                <col className="w-[16%]" />
                                <col className="w-[12%]" />
                                <col className="w-[10%]" />
                            </>
                        ) : (
                            <>
                                <col className="w-[32%]" />
                                <col className="w-[20%]" />
                                <col className="w-[18%]" />
                                <col className="w-[18%]" />
                                <col className="w-[12%]" />
                            </>
                        )}
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.nama}</th>
                            <th className={th}>{s.nik}</th>
                            <th className={th}>{s.telepon}</th>
                            <th className={th}>{s.posker}</th>
                            {jenis === 'dokter' ? <th className={th}>{s.poli}</th> : null}
                            {jenis === 'dokter' ? <th className={th}>{s.jadwalPraktik}</th> : null}
                            {pakaiVerifikasi ? <th className={th}>{s.status}</th> : null}
                            <th className={`${th} text-right`}>{s.aksi}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {data.data.map((p) => (
                            <tr
                                key={p.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3">
                                    <div className="flex items-center gap-2.5">
                                        {p.profile ? (
                                            <img
                                                src={`/storage/${jenis}/${p.profile}`}
                                                alt=""
                                                className="size-9 shrink-0 rounded-full object-cover"
                                            />
                                        ) : (
                                            <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-teal-700 text-[11px] font-bold text-white">
                                                {inisial(p.nama)}
                                            </span>
                                        )}
                                        <div className="min-w-0">
                                            <p className="truncate font-medium text-stone-900 dark:text-stone-100">
                                                {p.nama}
                                            </p>
                                            <p className="truncate text-xs text-stone-500">
                                                {p.namauser ? `${s.namaUser}: ${p.namauser.name}` : '—'}
                                            </p>
                                        </div>
                                    </div>
                                </td>
                                <td className="px-3 py-3 font-mono text-xs break-all">{p.nik || '—'}</td>
                                <td className="px-3 py-3 break-all">{p.telepon || '—'}</td>
                                <td className="px-3 py-3">{p.namastatuspegawai?.nama || '—'}</td>
                                {jenis === 'dokter' ? <td className="px-3 py-3">{p.namapoli?.nama || '—'}</td> : null}
                                {jenis === 'dokter' ? (
                                    <td className="px-3 py-3 text-xs text-stone-600 dark:text-stone-300">
                                        {p.jadwals.filter((j) => j.aktif).length === 0 ? (
                                            '—'
                                        ) : (
                                            <span
                                                title={p.jadwals
                                                    .filter((j) => j.aktif)
                                                    .map(
                                                        (j) =>
                                                            `${j.hari} ${j.jam_mulai?.slice(0, 5) ?? ''}–${j.jam_selesai?.slice(0, 5) ?? ''}`,
                                                    )
                                                    .join(' · ')}
                                            >
                                                {p.jadwals
                                                    .filter((j) => j.aktif)
                                                    .map((j) => j.hari)
                                                    .join(', ')}
                                            </span>
                                        )}
                                    </td>
                                ) : null}
                                {pakaiVerifikasi ? (
                                    <td className="px-3 py-3">
                                        <span
                                            className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${
                                                p.verifikasi === 2
                                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                                    : 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200'
                                            }`}
                                        >
                                            <i
                                                className={`fa-solid ${
                                                    p.verifikasi === 2 ? 'fa-circle-check' : 'fa-hourglass-half'
                                                }`}
                                                aria-hidden="true"
                                            />
                                            {p.verifikasi === 2 ? s.statusTerverifikasi : s.statusBelum}
                                        </span>
                                    </td>
                                ) : null}
                                <td className="px-3 py-3 text-right">
                                    {bolehUbah ? (
                                        <div className="flex items-center justify-end gap-1.5">
                                            {jenis === 'staff' ? (
                                                <button
                                                    type="button"
                                                    className={kelasTombolAksi}
                                                    title={s.aturAkses}
                                                    aria-label={s.aturAkses}
                                                    onClick={() => setAksesStaff(p)}
                                                >
                                                    <i className="fa-solid fa-user-gear" aria-hidden="true" />
                                                </button>
                                            ) : null}
                                            {jenis === 'dokter' ? (
                                                <button
                                                    type="button"
                                                    className={kelasTombolAksi}
                                                    title={s.jadwalPraktik}
                                                    aria-label={s.jadwalPraktik}
                                                    onClick={() => setJadwalDokter(p)}
                                                >
                                                    <i className="fa-solid fa-calendar-days" aria-hidden="true" />
                                                </button>
                                            ) : null}
                                            {pakaiVerifikasi ? (
                                                <button
                                                    type="button"
                                                    className="inline-flex size-8 items-center justify-center rounded-md bg-gradient-to-r from-teal-600 to-cyan-600 text-xs font-semibold text-white shadow-md shadow-teal-600/30 hover:from-teal-700 hover:to-cyan-700"
                                                    title={s.verifikasi}
                                                    aria-label={s.verifikasi}
                                                    onClick={() => setVerifikasiPegawai(p)}
                                                >
                                                    <i className="fa-solid fa-user-check" aria-hidden="true" />
                                                </button>
                                            ) : null}
                                            <button
                                                type="button"
                                                className={kelasTombolAksi}
                                                title={s.ubah}
                                                aria-label={s.ubah}
                                                onClick={() => bukaUbah(p)}
                                            >
                                                <i className="fa-solid fa-pen" aria-hidden="true" />
                                            </button>
                                            <button
                                                type="button"
                                                className="inline-flex size-8 items-center justify-center rounded-md border border-red-300 bg-white text-xs font-medium text-red-700 shadow-sm hover:bg-red-50 dark:border-red-900 dark:bg-stone-800 dark:hover:bg-red-950/40"
                                                title={s.hapus}
                                                aria-label={s.hapus}
                                                onClick={() => setHapusPegawai(p)}
                                            >
                                                <i className="fa-solid fa-trash" aria-hidden="true" />
                                            </button>
                                        </div>
                                    ) : (
                                        '—'
                                    )}
                                </td>
                            </tr>
                        ))}
                        {data.data.length === 0 ? (
                            <tr>
                                <td colSpan={jumlahKolom} className="px-4 py-10 text-center text-stone-500">
                                    <i
                                        className="fa-solid fa-users mb-3 block text-stone-300 text-4xl dark:text-stone-600"
                                        aria-hidden="true"
                                    />
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {isi(s.halamanDari, {
                            a: data.current_page,
                            b: data.last_page,
                            n: data.total,
                        })}
                    </span>
                    <span className="flex items-center gap-1.5">
                        <NomorHalaman
                            aktif={data.current_page}
                            total={data.last_page}
                            onPilih={(n) => router.visit(urlHalaman(n), { preserveScroll: true })}
                        />
                    </span>
                </div>
            </section>

            {formTerbuka ? (
                <FormPegawai
                    jenis={jenis}
                    pilihan={pilihan}
                    poli={poli}
                    awal={sunting}
                    onTutup={() => setFormTerbuka(false)}
                />
            ) : null}
            {verifikasiPegawai && jenis !== 'staff' ? (
                <ModalVerifikasiPegawai
                    jenis={jenis}
                    pegawai={verifikasiPegawai}
                    onTutup={() => setVerifikasiPegawai(null)}
                />
            ) : null}
            {jadwalDokter ? (
                <ModalJadwalDokter
                    dokter={jadwalDokter}
                    onTutup={() => setJadwalDokter(null)}
                    onSukses={(pesan) => setToastJadwal({ pesan, kunci: Date.now() })}
                />
            ) : null}
            {aksesStaff ? (
                <ModalAksesStaff
                    staff={aksesStaff}
                    onTutup={() => setAksesStaff(null)}
                    onSukses={() => {
                        setAksesStaff(null);
                        setToastAkses({ pesan: s.aksesDisimpan, kunci: Date.now() });
                    }}
                />
            ) : null}
            {toastAkses ? (
                <ToastLokal
                    pesan={toastAkses.pesan}
                    jenis="sukses"
                    kunci={toastAkses.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToastAkses(null)}
                />
            ) : null}
            {hapusPegawai ? (
                <ModalHapus
                    judul={s.hapusJudul.replace('{judul}', judul)}
                    keterangan={isi(s.hapusKonfirmasi, { judul: `${judul} ${hapusPegawai.nama}` })}
                    labelBatal={s.batal}
                    labelHapus={s.hapus}
                    terbuka
                    onBatal={() => setHapusPegawai(null)}
                    onYa={() =>
                        router.delete(`${endpoint}/${hapusPegawai.id}`, {
                            preserveScroll: true,
                            onSuccess: () => setHapusPegawai(null),
                        })
                    }
                />
            ) : null}
        </>
    );
}

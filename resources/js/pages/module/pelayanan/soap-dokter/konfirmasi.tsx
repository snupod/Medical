import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { ambilJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { enc, KartuPasien, type DataPasienUmum } from '../../../../components/Pelayanan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BerkasTersaji {
    id: number;
    original_name: string;
    url: string;
    description: string | null;
}

interface Props {
    pelayanan: DataPasienUmum;
    norawat: string;
}

interface BarisBerkas {
    file: File | null;
    description: string;
}

export default function KonfirmasiBerkas(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const jenis = page.url.startsWith('/pelayanan/soap-bidan') ? 'bidan' : 'dokter';

    const [keterangan, setKeterangan] = useState('');
    const [berkas, setBerkas] = useState<BarisBerkas[]>([{ file: null, description: '' }]);
    const [tersaji, setTersaji] = useState<BerkasTersaji[]>([]);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const muatBerkas = async () => {
        try {
            const balasan = await ambilJson<{ success: boolean; data: BerkasTersaji[] }>(
                `/pelayanan/soap-${jenis}/files/${enc(props.norawat)}`,
            );
            setTersaji(balasan.data ?? []);
        } catch {
            setTersaji([]);
        }
    };

    useEffect(() => {
        void muatBerkas();
        // Sekali saat halaman dibuka.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    const simpan = () => {
        const data = new FormData();
        data.append('nomor_rm', props.pelayanan.nomor_rm);
        data.append('nama', props.pelayanan.nama);
        data.append('seks', props.pelayanan.jenis_kelamin);
        data.append('penjamin', props.pelayanan.penjamin || '');
        data.append('tanggal_lahir', props.pelayanan.tanggal_lahir || '');
        data.append('umur', props.pelayanan.umur || '');
        data.append('keterangan', keterangan);
        berkas
            .filter((b) => b.file !== null)
            .forEach((b, i) => {
                data.append(`files[${i}][file]`, b.file as File);
                data.append(`files[${i}][description]`, b.description);
            });
        setMengirim(true);
        setGalat({});
        router.post(`/pelayanan/soap-${jenis}/konfirmasi/${enc(props.norawat)}`, data, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => void muatBerkas(),
            onError: (e) => setGalat(e),
            onFinish: () => setMengirim(false),
        });
    };

    const galatAtas = Object.values(galat).join(' · ');

    return (
        <AppLayout>
            <div className="space-y-4">
                <h1 className="mt-2 text-2xl font-bold">{s.berkasKonfirmasi}</h1>
                <Flash />
                <KartuPasien pelayanan={props.pelayanan} />
                {galatAtas ? (
                    <p className="rounded-lg bg-red-50 px-4 py-3 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-200">
                        {galatAtas}
                    </p>
                ) : null}

                {tersaji.length > 0 ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="mb-2 text-sm font-semibold">{s.berkasKonfirmasi}</h2>
                        <ul className="space-y-1.5 text-sm">
                            {tersaji.map((b) => (
                                <li key={b.id} className="flex flex-wrap items-center gap-2">
                                    <i className="fa-solid fa-file-circle-check text-teal-700" aria-hidden="true" />
                                    <a
                                        href={b.url}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="font-medium text-teal-700 hover:underline dark:text-teal-300"
                                    >
                                        {b.original_name}
                                    </a>
                                    {b.description ? <span className="text-stone-500">{b.description}</span> : null}
                                </li>
                            ))}
                        </ul>
                    </section>
                ) : null}

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="mb-3 flex items-center justify-between">
                        <h2 className="text-sm font-semibold">{s.unggahBerkas}</h2>
                        <button
                            type="button"
                            className={`${btnSecondary} px-2.5 py-1.5 text-xs`}
                            onClick={() => setBerkas((lama) => [...lama, { file: null, description: '' }])}
                        >
                            <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahBarisLagi}
                        </button>
                    </div>
                    <div className="space-y-2">
                        {berkas.map((b, i) => (
                            <div key={i} className="flex flex-wrap items-end gap-2">
                                <input
                                    type="file"
                                    onChange={(e) =>
                                        setBerkas((lama) =>
                                            lama.map((x, j) =>
                                                j === i ? { ...x, file: e.target.files?.[0] ?? null } : x,
                                            ),
                                        )
                                    }
                                    className={`${inputCls} w-72`}
                                    aria-label={s.berkas}
                                />
                                <input
                                    value={b.description}
                                    onChange={(e) =>
                                        setBerkas((lama) =>
                                            lama.map((x, j) => (j === i ? { ...x, description: e.target.value } : x)),
                                        )
                                    }
                                    placeholder={s.keteranganBerkas}
                                    className={`${inputCls} w-56`}
                                />
                                <button
                                    type="button"
                                    className="rounded-md p-2 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
                                    aria-label={s.hapus}
                                    onClick={() =>
                                        setBerkas((lama) => (lama.length > 1 ? lama.filter((_, j) => j !== i) : lama))
                                    }
                                >
                                    <i className="fa-solid fa-trash" aria-hidden="true" />
                                </button>
                            </div>
                        ))}
                    </div>
                    <div className="mt-4">
                        <Field label={s.catatan} error={galat.keterangan}>
                            <textarea
                                value={keterangan}
                                onChange={(e) => setKeterangan(e.target.value)}
                                rows={2}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                </section>
                <div className="flex items-center justify-end">
                    <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
        </AppLayout>
    );
}

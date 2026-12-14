import { Link, usePage } from '@inertiajs/react';

import { kamus } from '../bahasa';

import logo from '../assets/logo.png';
import { authBtnCls } from '../components/AuthShell';
import { btnSecondary } from '../components/Controls';
import type { SharedProps } from '../types';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const teks = {
        401: { judul: s.err401Judul, keterangan: s.err401Ket },
        403: { judul: s.err403Judul, keterangan: s.err403Ket },
        404: { judul: s.err404Judul, keterangan: s.err404Ket },
        419: { judul: s.err419Judul, keterangan: s.err419Ket },
        500: { judul: s.err500Judul, keterangan: s.err500Ket },
    }[error.status] ?? { judul: s.err500Judul, keterangan: error.message || s.err500Ket };

    return (
        <div className="flex min-h-screen items-center justify-center bg-gradient-to-br from-blue-800 via-cyan-600 to-teal-500 px-4 py-10">
            <main className="w-full max-w-md rounded-2xl bg-white p-8 text-center shadow-2xl">
                <img src={logo} alt="" className="mx-auto size-20 rounded-xl object-contain" />
                <p className="mt-5 bg-gradient-to-r from-blue-700 via-cyan-600 to-teal-500 bg-clip-text text-6xl font-extrabold text-transparent">
                    {error.status}
                </p>
                <h1 className="mt-2 text-xl font-bold text-stone-900">{teks.judul}</h1>
                <p className="mt-2 text-sm text-stone-500">{teks.keterangan}</p>
                <div className="mt-6 flex flex-col gap-2 sm:flex-row">
                    <Link href="/" className={`${authBtnCls} flex-1`}>
                        {s.keBeranda}
                    </Link>
                    <button type="button" className={`${btnSecondary} flex-1`} onClick={() => window.history.back()}>
                        {s.kembali}
                    </button>
                </div>
            </main>
        </div>
    );
}

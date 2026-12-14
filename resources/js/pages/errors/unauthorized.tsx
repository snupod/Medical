import { Link, usePage } from '@inertiajs/react';

import { kamus } from '../../bahasa';
import logo from '../../assets/logo.png';
import { authBtnCls } from '../../components/AuthShell';
import { btnSecondary } from '../../components/Controls';
import type { SharedProps } from '../../types';

interface Props {
    title: string;
    message: string;
}

export default function Unauthorized({ title, message }: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];

    return (
        <div className="flex min-h-screen items-center justify-center bg-gradient-to-br from-blue-800 via-cyan-600 to-teal-500 px-4 py-10">
            <main className="w-full max-w-md rounded-2xl bg-white p-8 text-center shadow-2xl">
                <img src={logo} alt="" className="mx-auto size-20 rounded-xl object-cover" />
                <span className="mx-auto mt-5 flex size-14 items-center justify-center rounded-full bg-amber-50 text-amber-600">
                    <i className="fa-solid fa-lock text-2xl" aria-hidden="true" />
                </span>
                <h1 className="mt-3 text-xl font-bold text-stone-900">{title}</h1>
                <p className="mt-2 text-sm text-stone-600">{message}</p>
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

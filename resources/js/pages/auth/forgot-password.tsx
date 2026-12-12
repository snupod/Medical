import { Form, Link, usePage } from '@inertiajs/react';

import { kamus } from '../../bahasa';

import AuthShell, { authBtnCls, authInputCls } from '../../components/AuthShell';
import type { SharedProps } from '../../types';
import { Flash } from '../../components/Controls';

function IkonSurat() {
    return (
        <i
            className="fa-solid fa-envelope pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-stone-400 text-xl"
            aria-hidden="true"
        />
    );
}

export default function ForgotPassword() {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <AuthShell>
            <h2 className="text-center text-lg font-semibold text-stone-800">{s.lupaJudul}</h2>
            <p className="mt-2 text-center text-sm text-stone-500">{s.lupaKeterangan}</p>

            <div className="mt-5">
                <Flash />
            </div>

            <Form action="/forgot-password" method="post" className="mt-5 space-y-4">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <div className="relative">
                                <label htmlFor="email" className="sr-only">
                                    Email
                                </label>
                                <IkonSurat />
                                <input
                                    id="email"
                                    name="email"
                                    type="email"
                                    required
                                    autoFocus
                                    autoComplete="email"
                                    placeholder={s.email}
                                    className={authInputCls}
                                />
                            </div>
                            {errors.email ? (
                                <p className="mt-1 text-xs font-medium text-red-700">{errors.email}</p>
                            ) : null}
                        </div>
                        <button type="submit" className={authBtnCls} disabled={processing}>
                            {processing ? s.memproses : s.kirimTautan}
                        </button>
                    </>
                )}
            </Form>

            <p className="mt-5 text-center text-sm text-stone-500">
                <Link href="/login" className="hover:text-teal-600 hover:underline">
                    {s.kembaliMasuk}
                </Link>
            </p>
        </AuthShell>
    );
}

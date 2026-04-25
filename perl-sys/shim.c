/*
 * C shim that exposes Perl macro-based APIs as real functions.
 *
 * With MULTIPLICITY, each function receives the interpreter pointer
 * and sets up the local aTHX context via PERL_SET_THX / dTHXa.
 * Without MULTIPLICITY, the implicit global is used.
 */

#include "EXTERN.h"
#include "perl.h"
#include "XSUB.h"

EXTERN_C void boot_DynaLoader(pTHX_ CV *cv);

EXTERN_C void
pe_xs_init(pTHX)
{
    static const char file[] = __FILE__;
    dXSUB_SYS;
    PERL_UNUSED_CONTEXT;
    newXS("DynaLoader::boot_DynaLoader", boot_DynaLoader, file);
}

#ifdef MULTIPLICITY
#  define PE_SETUP  dTHXa(interp); PERL_SET_THX(interp)
#else
#  define PE_SETUP  /* nothing */
#endif

#ifdef MULTIPLICITY
#  define PE_pTHX   PerlInterpreter *interp
#  define PE_pTHX_  PerlInterpreter *interp,
#else
#  define PE_pTHX   void
#  define PE_pTHX_
#endif

/* ── SV accessors ─────────────────────────────────── */

IV pe_SvIV(PE_pTHX_ SV *sv) {
    PE_SETUP;
    return SvIV(sv);
}

UV pe_SvUV(PE_pTHX_ SV *sv) {
    PE_SETUP;
    return SvUV(sv);
}

NV pe_SvNV(PE_pTHX_ SV *sv) {
    PE_SETUP;
    return SvNV(sv);
}

char *pe_SvPV(PE_pTHX_ SV *sv, STRLEN *len) {
    PE_SETUP;
    return SvPV(sv, *len);
}

int pe_SvTRUE(PE_pTHX_ SV *sv) {
    PE_SETUP;
    return SvTRUE(sv) ? 1 : 0;
}

int pe_SvOK(PE_pTHX_ SV *sv) {
    PE_SETUP;
    return SvOK(sv) ? 1 : 0;
}

IV pe_SvTYPE(SV *sv) {
    return (IV)SvTYPE(sv);
}

/* ── SV creators ──────────────────────────────────── */

SV *pe_newSViv(PE_pTHX_ IV iv) {
    PE_SETUP;
    return newSViv(iv);
}

SV *pe_newSVuv(PE_pTHX_ UV uv) {
    PE_SETUP;
    return newSVuv(uv);
}

SV *pe_newSVnv(PE_pTHX_ NV nv) {
    PE_SETUP;
    return newSVnv(nv);
}

SV *pe_newSVpv(PE_pTHX_ const char *s, STRLEN len) {
    PE_SETUP;
    return newSVpv(s, len);
}

SV *pe_newSVpvn(PE_pTHX_ const char *s, STRLEN len) {
    PE_SETUP;
    return newSVpvn(s, len);
}

SV *pe_sv_newmortal(PE_pTHX) {
    PE_SETUP;
    return sv_newmortal();
}

/* ── Reference counting ───────────────────────────── */

SV *pe_SvREFCNT_inc(SV *sv) {
    return SvREFCNT_inc(sv);
}

void pe_SvREFCNT_dec(PE_pTHX_ SV *sv) {
    PE_SETUP;
    SvREFCNT_dec(sv);
}

/* ── AV (array) ───────────────────────────────────── */

SSize_t pe_av_len(PE_pTHX_ AV *av) {
    PE_SETUP;
    return av_len(av);
}

SV **pe_av_fetch(PE_pTHX_ AV *av, SSize_t key, I32 lval) {
    PE_SETUP;
    return av_fetch(av, key, lval);
}

void pe_av_push(PE_pTHX_ AV *av, SV *val) {
    PE_SETUP;
    av_push(av, val);
}

AV *pe_newAV(PE_pTHX) {
    PE_SETUP;
    return newAV();
}

/* ── HV (hash) ────────────────────────────────────── */

SV **pe_hv_fetch(PE_pTHX_ HV *hv, const char *key, U32 klen, I32 lval) {
    PE_SETUP;
    return hv_fetch(hv, key, klen, lval);
}

SV **pe_hv_store(PE_pTHX_ HV *hv, const char *key, U32 klen, SV *val, U32 hash) {
    PE_SETUP;
    return hv_store(hv, key, klen, val, hash);
}

HV *pe_newHV(PE_pTHX) {
    PE_SETUP;
    return newHV();
}

/* ── Eval / variable access wrappers ──────────────── */

SV *pe_eval_pv(PE_pTHX_ const char *code, I32 croak_on_error) {
    PE_SETUP;
    return eval_pv(code, croak_on_error);
}

SV *pe_get_sv(PE_pTHX_ const char *name, I32 flags) {
    PE_SETUP;
    return get_sv(name, flags);
}

AV *pe_get_av(PE_pTHX_ const char *name, I32 flags) {
    PE_SETUP;
    return get_av(name, flags);
}

HV *pe_get_hv(PE_pTHX_ const char *name, I32 flags) {
    PE_SETUP;
    return get_hv(name, flags);
}

/* ── Runtime init / shutdown ───────────────────────── */

void pe_sys_init3(int *argc, char ***argv, char ***env) {
    PERL_SYS_INIT3(argc, argv, env);
}

void pe_sys_term(void) {
    PERL_SYS_TERM();
}

void pe_set_context(PerlInterpreter *interp) {
    PERL_SET_CONTEXT(interp);
}

/* ── Introspection ────────────────────────────────── */

int pe_has_multiplicity(void) {
#ifdef MULTIPLICITY
    return 1;
#else
    return 0;
#endif
}

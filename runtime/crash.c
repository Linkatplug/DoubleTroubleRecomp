/* Rapport automatique en cas de plantage (réglage debug.crash_report) : exception non gérée (Windows, avec un
 * minidump plantage.dmp) ou arrêt du jeu recompilé (rt_fatal). Actif seulement si l'hôte l'a installé, pour que
 * les essais sans fenêtre n'écrivent rien. Un plantage interne au pilote graphique (__fastfail) échappe à Windows
 * et ne peut pas être rapporté ici. */
#include <stdio.h>
#include <string.h>
#include "menu.h"
#include "report.h"

static int installed, reported;

void crash_fatal(const char *why) {
    char d[400];
    if (!installed || reported || !settings.crash_report) return;
    reported = 1;
    snprintf(d, sizeof d, "arrêt du jeu recompilé : %s", why ? why : "?");
    report_write(BUG_PLANTAGE, "", NULL, 0, 0, d);
}

#ifdef _WIN32
#include <windows.h>
#include <dbghelp.h>

typedef BOOL(WINAPI *MiniDumpFn)(HANDLE, DWORD, HANDLE, MINIDUMP_TYPE, PMINIDUMP_EXCEPTION_INFORMATION,
                                 PMINIDUMP_USER_STREAM_INFORMATION, PMINIDUMP_CALLBACK_INFORMATION);

static void write_minidump(const char *dir, EXCEPTION_POINTERS *ep) {
    char path[800];
    HMODULE dbg = LoadLibraryA("dbghelp.dll");
    MiniDumpFn dump = dbg ? (MiniDumpFn)(void *)GetProcAddress(dbg, "MiniDumpWriteDump") : NULL;
    HANDLE f;
    MINIDUMP_EXCEPTION_INFORMATION mei;
    if (!dump) return;
    snprintf(path, sizeof path, "%s\\plantage.dmp", dir);
    f = CreateFileA(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE) return;
    mei.ThreadId = GetCurrentThreadId();
    mei.ExceptionPointers = ep;
    mei.ClientPointers = FALSE;
    dump(GetCurrentProcess(), GetCurrentProcessId(), f, MiniDumpNormal, &mei, NULL, NULL);
    CloseHandle(f);
}

static LONG WINAPI on_crash(EXCEPTION_POINTERS *ep) {
    char d[600], mod_name[MAX_PATH] = "?";
    HMODULE mod = NULL;
    const char *dir;
    void *addr = ep->ExceptionRecord->ExceptionAddress;
    if (reported || !settings.crash_report) return EXCEPTION_CONTINUE_SEARCH;
    reported = 1;
    if (GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                           (LPCSTR)addr, &mod))
        GetModuleFileNameA(mod, mod_name, sizeof mod_name);
    snprintf(d, sizeof d, "exception 0x%08lX à l'adresse %p (module %s, décalage 0x%llx)",
             (unsigned long)ep->ExceptionRecord->ExceptionCode, addr, mod_name,
             mod ? (unsigned long long)((const char *)addr - (const char *)mod) : 0ull);
    dir = report_write(BUG_PLANTAGE, "", NULL, 0, 0, d);
    if (dir) write_minidump(dir, ep);
    return EXCEPTION_CONTINUE_SEARCH;                      /* Windows termine le programme comme d'habitude */
}

void crash_install(void) { installed = 1; SetUnhandledExceptionFilter(on_crash); }
#else
void crash_install(void) { installed = 1; }
#endif

#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <windows.h>
#include <winver.h>

#include "messages.h"
#include "sample-resources.h"

struct SampleTextReport {
	DWORD characters;
	DWORD lines;
	DWORD digits;
};

static HINSTANCE module;
static __declspec(thread) DWORD reportsAttempted;
static __declspec(thread) DWORD lastFingerprint = 2166136261u;
static volatile LONG threadsWithReports;

class ThreadReports {
public:
	DWORD completed = 0;
	~ThreadReports() {
		if (completed) InterlockedIncrement(&threadsWithReports);
	}
};

static thread_local ThreadReports threadReports;

static void NTAPI resetThreadReport(PVOID, DWORD reason, PVOID) {
	if (reason == DLL_PROCESS_ATTACH || reason == DLL_THREAD_ATTACH) {
		reportsAttempted = 0;
		lastFingerprint = 2166136261u;
	}
}

#pragma section(".CRT$XLB", read)
extern "C" __declspec(allocate(".CRT$XLB")) const PIMAGE_TLS_CALLBACK sampleTlsCallback = resetThreadReport;
#ifdef _M_IX86
#pragma comment(linker, "/include:_sampleTlsCallback")
#else
#pragma comment(linker, "/include:sampleTlsCallback")
#endif

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID) {
	if (reason == DLL_PROCESS_ATTACH) module = instance;
	return TRUE;
}

// Keep an ordinary C++ export alongside the C interface for demangling.
namespace pelite_sample {
	__declspec(dllexport) DWORD CountLines(PCWSTR text, DWORD length) noexcept {
		DWORD lines = length ? 1 : 0;
		for (DWORD i = 1; i < length; ++i) {
			const WCHAR previous = text[i - 1];
			if (previous == L'\n' || (previous == L'\r' && text[i] != L'\n')) ++lines;
		}
		return lines;
	}
}

struct SampleDescriptor {
	DWORD size;
	DWORD version;
	PCWSTR name;
	PCSTR schema;
	LANGID languages[2];
};

extern "C" const DWORD SampleLibraryVersion = 0x00010300;

#pragma section(".sample", read, shared)
extern "C" __declspec(allocate(".sample")) const SampleDescriptor SampleFixtureDescriptor = {
	sizeof(SampleDescriptor), 0x00010300, L"PeLite Sample Library", "REPORT_SCHEMA",
	{ MAKELANGID(LANG_ENGLISH, SUBLANG_ENGLISH_US), MAKELANGID(LANG_FRENCH, SUBLANG_FRENCH) },
};

extern "C" {
	// Give the address converter a stable RVA in the zero-filled tail of .data.
	alignas(4096) BYTE SampleScratchPage[8192];
}

extern "C" DWORD SampleFingerprint(PCWSTR text, DWORD length) {
	DWORD value = 2166136261u;
	for (DWORD i = 0; i < length; ++i) value = (value ^ text[i]) * 16777619u;
	return value;
}

extern "C" BOOL SampleAnalyzeText(PCWSTR text, DWORD length, SampleTextReport* output) {
	if (!text || !output) return FALSE;
	SampleTextReport report = { length, pelite_sample::CountLines(text, length), 0 };
	WORD characterTypes[64];
	__try {
		for (DWORD offset = 0; offset < length;) {
			const DWORD remaining = length - offset;
			const int count = remaining < ARRAYSIZE(characterTypes) ? static_cast<int>(remaining) : ARRAYSIZE(characterTypes);
			if (!GetStringTypeW(CT_CTYPE1, text + offset, count, characterTypes)) return FALSE;
			for (int i = 0; i < count; ++i) {
				if (characterTypes[i] & C1_DIGIT) ++report.digits;
			}
			offset += count;
		}
		lastFingerprint = SampleFingerprint(text, length);
		*output = report;
	} __finally {
		++reportsAttempted;
	}
	++threadReports.completed;
	return TRUE;
}

extern "C" DWORD SampleThreadReports(DWORD* fingerprint) {
	if (fingerprint) *fingerprint = lastFingerprint;
	return reportsAttempted;
}

extern "C" DWORD SampleCompletedReports(LONG* detachedThreads) {
	if (detachedThreads) *detachedThreads = InterlockedCompareExchange(&threadsWithReports, 0, 0);
	return threadReports.completed;
}

extern "C" BOOL SamplePackReport(const SampleTextReport* report, WORD* networkOrderWords) {
	if (!report || !networkOrderWords || report->characters > MAXWORD || report->lines > MAXWORD || report->digits > MAXWORD) return FALSE;
	networkOrderWords[0] = htons(static_cast<WORD>(report->characters));
	networkOrderWords[1] = htons(static_cast<WORD>(report->lines));
	networkOrderWords[2] = htons(static_cast<WORD>(report->digits));
	return TRUE;
}

extern "C" DWORD SampleFileVersionSize(PCWSTR path) {
	return GetFileVersionInfoSizeW(path, nullptr);
}

extern "C" DWORD SampleStatusMessage(BOOL valid, LANGID language, PWSTR output, DWORD capacity) {
	if (!output || !capacity) return 0;
	const DWORD message = valid ? SAMPLE_REPORT_READY : SAMPLE_REPORT_INVALID;
	return FormatMessageW(FORMAT_MESSAGE_FROM_HMODULE | FORMAT_MESSAGE_IGNORE_INSERTS,
		module, message, language, output, capacity, nullptr);
}

struct MissingLabel {};
struct EmptyLabel {};

class UnwindMarker {
public:
	explicit UnwindMarker(bool& exited) : exited(exited) {}
	~UnwindMarker() { exited = true; }
private:
	bool& exited;
};

static __declspec(noinline) void checkLabel(PCWSTR label, bool& exited) {
	const UnwindMarker marker(exited);
	if (!label) throw MissingLabel{};
	if (!label[0]) throw EmptyLabel{};
}

extern "C" DWORD SampleCheckCppExceptions(PCWSTR label, BOOL* scopeExited) {
	bool exited = false;
	DWORD status = ERROR_SUCCESS;
	try {
		checkLabel(label, exited);
	} catch (const MissingLabel&) {
		status = ERROR_INVALID_PARAMETER;
	} catch (const EmptyLabel&) {
		status = ERROR_INVALID_DATA;
	}
	if (scopeExited) *scopeExited = exited;
	return status;
}

static INT_PTR CALLBACK aboutDialog(HWND dialog, UINT message, WPARAM wParam, LPARAM) {
	if (message == WM_INITDIALOG) return TRUE;
	if (message == WM_COMMAND && (LOWORD(wParam) == IDOK || LOWORD(wParam) == IDCANCEL)) {
		EndDialog(dialog, LOWORD(wParam));
		return TRUE;
	}
	return FALSE;
}

extern "C" INT_PTR SampleShowAbout(HWND owner) {
	return DialogBoxParamW(module, MAKEINTRESOURCEW(IDD_ABOUT), owner, aboutDialog, 0);
}

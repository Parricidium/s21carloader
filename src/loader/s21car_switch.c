/* s21carloader: this car's switch. The launcher lists every .dll of its mods folder: while this one is there (not
 * renamed .disabled), s21carloader adds the car of the folder with the same name. It does nothing itself. */
#include <windows.h>
BOOL WINAPI DllMain(HINSTANCE self, DWORD reason, LPVOID reserved) {
    (void)self; (void)reason; (void)reserved;
    return TRUE;
}

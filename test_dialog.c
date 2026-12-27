#include <assert.h>
#include "kausshair.c"

int main(void){
    instance=GetModuleHandleW(NULL);
    INITCOMMONCONTROLSEX cc={sizeof(cc),ICC_HOTKEY_CLASS};
    assert(InitCommonControlsEx(&cc));
    assert(GetTempFileNameW(L"build",L"kas",0,path));
    assert(GetTempFileNameW(L"build",L"kat",0,temp));
    s=defaults;s.visible=0;
    WNDCLASSW wc={0};wc.hInstance=instance;wc.lpfnWndProc=DefWindowProcW;
    wc.lpszClassName=L"KausshairDialogTest";assert(RegisterClassW(&wc));
    overlay=CreateWindowExW(WS_EX_LAYERED,wc.lpszClassName,L"",WS_POPUP,-20000,-20000,1,1,NULL,NULL,instance,NULL);
    marker=CreateWindowExW(WS_EX_LAYERED,wc.lpszClassName,L"",WS_POPUP,-20000,-20000,1,1,NULL,NULL,instance,NULL);
    notice=CreateWindowExW(WS_EX_LAYERED,L"STATIC",L"",WS_POPUP,-20000,-20000,1,1,NULL,NULL,instance,NULL);
    assert(overlay && marker && notice && makeMarker());
    assert(CreateDialogParamW(instance,MAKEINTRESOURCEW(1),NULL,dialog,0));
    assert(SendDlgItemMessageW(panel,145,CB_GETCOUNT,0,0)==WEAPON_COUNT);
    assert(SendDlgItemMessageW(panel,145,CB_GETCURSEL,0,0)==0);
    assert(SendDlgItemMessageW(panel,146,HKM_GETHOTKEY,0,0)==defaults.cycleKey);
    assert(SendDlgItemMessageW(panel,147,HKM_GETHOTKEY,0,0)==defaults.previousKey);
    monitor.left=-20000;monitor.right=-18080;monitor.top=-20000;monitor.bottom=-18920;
    SendMessageW(panel,WM_HOTKEY,3,0);
    assert(s.weapon==1 && SendDlgItemMessageW(panel,145,CB_GETCURSEL,0,0)==1);
    assert(IsWindowVisible(notice));
    WCHAR label[32];GetWindowTextW(notice,label,32);assert(!wcscmp(label,L"Ares (ADS)"));
    SendMessageW(panel,WM_HOTKEY,4,0);
    assert(s.weapon==0 && SendDlgItemMessageW(panel,145,CB_GETCURSEL,0,0)==0);
    GetWindowTextW(notice,label,32);assert(!wcscmp(label,L"Stinger"));
    SendMessageW(panel,WM_HOTKEY,4,0);
    assert(s.weapon==WEAPON_COUNT-1 && SendDlgItemMessageW(panel,145,CB_GETCURSEL,0,0)==WEAPON_COUNT-1);
    GetWindowTextW(notice,label,32);assert(!wcscmp(label,L"Frenzy"));
    SendMessageW(panel,WM_TIMER,3,0);assert(!IsWindowVisible(notice));
    SendDlgItemMessageW(panel,145,CB_SETCURSEL,3,0);
    SendMessageW(panel,WM_COMMAND,MAKEWPARAM(145,CBN_SELCHANGE),(LPARAM)GetDlgItem(panel,145));
    assert(s.weapon==3 && saved);
    SendDlgItemMessageW(panel,145,CB_GETLBTEXT,5,(LPARAM)label);assert(!wcscmp(label,L"Vandal"));
    SendDlgItemMessageW(panel,145,CB_GETLBTEXT,6,(LPARAM)label);assert(!wcscmp(label,L"Frenzy"));
    SendDlgItemMessageW(panel,145,CB_SETCURSEL,6,0);
    SendMessageW(panel,WM_COMMAND,MAKEWPARAM(145,CBN_SELCHANGE),(LPARAM)GetDlgItem(panel,145));
    assert(s.weapon==6 && saved);
    DestroyWindow(panel);DestroyWindow(overlay);
    DeleteFileW(path);DeleteFileW(temp);
    return 0;
}

#include <assert.h>
#include "kausshair.c"

static void checkVersion(HANDLE file,DWORD bytes,int dot,int theme){
    DWORD written;Settings original=defaults,loaded=defaults;
    original.shape=1;original.size=15;original.dot=1;original.theme=2;
    original.guideKey=0x0354;original.guideGain=175;
    original.weapon=3;original.cycleKey=0x0355;
    original.previousKey=0x0359;
    SetFilePointer(file,0,NULL,FILE_BEGIN);
    assert(WriteFile(file,&original,bytes,&written,NULL) && written==bytes);
    assert(SetEndOfFile(file));
    SetFilePointer(file,0,NULL,FILE_BEGIN);
    assert(readSettings(file,&loaded));
    assert(loaded.shape==1 && loaded.size==15 && loaded.dot==dot && loaded.theme==theme);
    if(bytes<=offsetof(Settings,guideKey))assert(loaded.guideKey==defaults.guideKey && loaded.guideGain==defaults.guideGain);
    else assert(loaded.guideKey==0x0354 && loaded.guideGain==175);
    assert(loaded.crouchKey==VK_LSHIFT && loaded.crouchToggle==0);
    if(bytes<=offsetof(Settings,weapon))assert(loaded.weapon==0 && loaded.cycleKey==defaults.cycleKey);
    else assert(loaded.weapon==3 && loaded.cycleKey==0x0355);
    if(bytes<=offsetof(Settings,previousKey))assert(loaded.previousKey==defaults.previousKey);
    else assert(loaded.previousKey==0x0359);
}

int main(void){
    WCHAR path[MAX_PATH];
    assert(GetTempFileNameW(L"build",L"kau",0,path));
    HANDLE file=CreateFileW(path,GENERIC_READ|GENERIC_WRITE,0,NULL,OPEN_EXISTING,
        FILE_ATTRIBUTE_TEMPORARY|FILE_FLAG_DELETE_ON_CLOSE,NULL);
    assert(file!=INVALID_HANDLE_VALUE);
    checkVersion(file,(DWORD)offsetof(Settings,dot),0,0);
    checkVersion(file,(DWORD)offsetof(Settings,guideKey),1,2);
    checkVersion(file,(DWORD)offsetof(Settings,crouchKey),1,2);
    checkVersion(file,(DWORD)offsetof(Settings,weapon),1,2);
    checkVersion(file,(DWORD)offsetof(Settings,previousKey),1,2);
    checkVersion(file,(DWORD)sizeof(Settings),1,2);
    Settings invalid=defaults,loaded=defaults;DWORD n;
    invalid.guideGain=401;
    SetFilePointer(file,0,NULL,FILE_BEGIN);
    assert(WriteFile(file,&invalid,sizeof(invalid),&n,NULL));
    SetFilePointer(file,0,NULL,FILE_BEGIN);
    assert(!readSettings(file,&loaded));
    s=defaults;
    assert(decode(L"KAU1-001002066401-FFFFFF321524",&loaded));
    assert(loaded.size==16 && loaded.stroke==2 && loaded.gap==6);
    assert(!decode(L"KAU1-invalid",&loaded));
    CloseHandle(file);

    WNDCLASSW wc={0};wc.lpfnWndProc=DefWindowProcW;
    wc.hInstance=GetModuleHandleW(NULL);wc.lpszClassName=L"KausshairRawInputTest";
    assert(RegisterClassW(&wc));
    HWND target=CreateWindowExW(0,wc.lpszClassName,L"",0,0,0,0,0,HWND_MESSAGE,NULL,wc.hInstance,NULL);
    assert(target);
    RAWINPUTDEVICE device={0x01,0x02,RIDEV_INPUTSINK|RIDEV_DEVNOTIFY,target};
    assert(RegisterRawInputDevices(&device,1,sizeof(device)));
    RAWINPUTDEVICE registered[4];UINT count=4;
    assert(GetRegisteredRawInputDevices(registered,&count,sizeof(device))!=((UINT)-1));
    assert(count==1 && registered[0].hwndTarget==target && (registered[0].dwFlags&RIDEV_INPUTSINK));
    device.dwFlags=RIDEV_REMOVE;device.hwndTarget=NULL;
    assert(RegisterRawInputDevices(&device,1,sizeof(device)));
    panel=target;
    s=defaults;
    crouchUpdate(TRUE);assert(crouched);
    crouchUpdate(FALSE);assert(!crouched);
    s.crouchToggle=1;
    crouchUpdate(TRUE);assert(crouched);
    crouchUpdate(TRUE);assert(crouched);
    crouchUpdate(FALSE);assert(crouched);
    crouchUpdate(TRUE);assert(!crouched);
    crouchUpdate(FALSE);
    s=defaults;
    marker=CreateWindowExW(WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW,
        wc.lpszClassName,L"",WS_POPUP,-20000,-20000,1,1,NULL,NULL,wc.hInstance,NULL);
    assert(marker && makeMarker());
    monitor.left=-20000;monitor.top=-20000;monitor.right=-18080;monitor.bottom=-18920;
    assert(guideEnable(TRUE));
    RAWMOUSE mouse={0};mouse.usButtonFlags=RI_MOUSE_LEFT_BUTTON_DOWN;
    guideInput(&mouse);
    assert(recoil.pressed && markerShown && IsWindowVisible(marker));
    recoil_tick(&recoil,.6,0);guideDraw();RECT before,after;
    assert(GetWindowRect(marker,&before));
    crouchUpdate(TRUE);guideDraw();
    assert(GetWindowRect(marker,&after) && after.top>before.top);
    crouchUpdate(FALSE);guideDraw();
    assert(GetWindowRect(marker,&after) && after.top==before.top && after.left==before.left);
    mouse.usButtonFlags=0;mouse.lLastX=30000;mouse.lLastY=30000;guideInput(&mouse);guideDraw();
    assert(GetWindowRect(marker,&after) && after.left==before.left && after.top==before.top);
    mouse.lLastX=-30000;mouse.lLastY=-30000;guideInput(&mouse);guideDraw();
    assert(GetWindowRect(marker,&after) && after.left==before.left && after.top==before.top);
    recoil_tick(&recoil,.1,0);guideDraw();
    assert(GetWindowRect(marker,&after) && after.top<before.top);
    before=after;recoil_tick(&recoil,.1,0);guideDraw();
    assert(GetWindowRect(marker,&after) && after.left<before.left);
    mouse.usButtonFlags=RI_MOUSE_LEFT_BUTTON_UP;mouse.lLastY=0;guideInput(&mouse);
    assert(!recoil.pressed && !markerShown && !IsWindowVisible(marker));
    assert(recoil.age>0);
    selectWeapon(1,FALSE);assert(s.weapon==1 && recoil.age==0);
    assert(dialog(panel,WM_HOTKEY,3,0));assert(s.weapon==2);
    for(int i=0;i<WEAPON_COUNT-2;i++)dialog(panel,WM_HOTKEY,3,0);
    assert(s.weapon==0);
    assert(dialog(panel,WM_HOTKEY,4,0));assert(s.weapon==WEAPON_COUNT-1);
    assert(dialog(panel,WM_HOTKEY,3,0));assert(s.weapon==0);
    assert(dialog(panel,WM_HOTKEY,4,0));assert(s.weapon==WEAPON_COUNT-1);
    assert(dialog(panel,WM_HOTKEY,4,0));assert(s.weapon==WEAPON_COUNT-2);
    assert(guideEnable(FALSE));
    assert(recoil.age==0 && !guideEnabled);
    DestroyWindow(marker);
    DestroyWindow(target);
    return 0;
}

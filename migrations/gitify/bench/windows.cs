using System;
using System.Runtime.InteropServices;

public static class Windows
{
    delegate bool WindowVisitor(IntPtr window, IntPtr state);

    public struct Rect { public int Left, Top, Right, Bottom; }
    public struct Point { public int X, Y; }

    [StructLayout(LayoutKind.Sequential)]
    public struct MemoryCounters
    {
        public uint Size, PageFaults;
        public ulong PeakWorkingSet, WorkingSet, PeakPagedPool, PagedPool, PeakNonPagedPool, NonPagedPool, Commit, PeakCommit, PrivateCommit, PrivateWorkingSet, SharedCommit;
    }

    [DllImport("user32.dll")] static extern bool EnumWindows(WindowVisitor visitor, IntPtr state);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr window, uint kind);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
    [DllImport("kernel32.dll")] static extern bool K32GetProcessMemoryInfo(IntPtr process, ref MemoryCounters counters, uint size);

    public static IntPtr FindVisible(uint processId)
    {
        IntPtr found = IntPtr.Zero;
        EnumWindows((window, state) =>
        {
            uint owner;
            Rect rect;
            GetWindowThreadProcessId(window, out owner);
            if (owner != processId || !IsWindowVisible(window)) return true;
            GetClientRect(window, out rect);
            if (rect.Right < 400 || rect.Bottom < 300) return true;
            found = window;
            return false;
        }, IntPtr.Zero);
        return found;
    }

    public static void MoveTo(IntPtr window, int x, int y)
    {
        const uint keepSizeOrderAndFocus = 0x0001 | 0x0004 | 0x0010;
        SetWindowPos(window, IntPtr.Zero, x, y, 0, 0, keepSizeOrderAndFocus);
    }

    public static string ClientSize(IntPtr window)
    {
        Rect rect;
        GetClientRect(window, out rect);
        return rect.Right + "x" + rect.Bottom;
    }

    public static bool IsUncovered(IntPtr window)
    {
        Rect rect;
        GetWindowRect(window, out rect);
        Point centre = new Point { X = (rect.Left + rect.Right) / 2, Y = (rect.Top + rect.Bottom) / 2 };
        return GetAncestor(WindowFromPoint(centre), 2) == window;
    }

    public static MemoryCounters ReadMemory(IntPtr process)
    {
        MemoryCounters counters = new MemoryCounters();
        counters.Size = (uint)Marshal.SizeOf(typeof(MemoryCounters));
        if (!K32GetProcessMemoryInfo(process, ref counters, counters.Size))
            throw new Exception("could not read process memory");
        return counters;
    }
}

using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Threading;

public static class Control
{
    public struct Rect { public int Left, Top, Right, Bottom; }
    public struct Point { public int X, Y; }

    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr window, uint message, IntPtr word, IntPtr extra);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr window, IntPtr canvas, uint flags);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr window, ref Point point);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);

    const uint MouseMove = 0x200, LeftDown = 0x201, LeftUp = 0x202, RightDown = 0x204, RightUp = 0x205, Wheel = 0x20A;
    const uint KeyDown = 0x100, KeyUp = 0x101, Character = 0x102;

    static double Scale(IntPtr window) { return GetDpiForWindow(window) / 96.0; }

    static IntPtr Pack(int x, int y) { return (IntPtr)((y << 16) | (x & 0xFFFF)); }

    static IntPtr Place(IntPtr window, int x, int y)
    {
        double scale = Scale(window);
        return Pack((int)(x * scale), (int)(y * scale));
    }

    public static void Move(IntPtr window, int x, int y)
    {
        PostMessage(window, MouseMove, IntPtr.Zero, Place(window, x, y));
        Thread.Sleep(30);
    }

    public static void Click(IntPtr window, int x, int y)
    {
        Move(window, x, y);
        PostMessage(window, LeftDown, (IntPtr)1, Place(window, x, y));
        PostMessage(window, LeftUp, IntPtr.Zero, Place(window, x, y));
        Thread.Sleep(30);
    }

    public static void RightClick(IntPtr window, int x, int y)
    {
        Move(window, x, y);
        PostMessage(window, RightDown, (IntPtr)2, Place(window, x, y));
        PostMessage(window, RightUp, IntPtr.Zero, Place(window, x, y));
        Thread.Sleep(30);
    }

    public static void Drag(IntPtr window, int x, int fromY, int toY)
    {
        Move(window, x, fromY);
        PostMessage(window, LeftDown, (IntPtr)1, Place(window, x, fromY));
        for (int step = 1; step <= 10; step++)
        {
            PostMessage(window, MouseMove, (IntPtr)1, Place(window, x, fromY + (toY - fromY) * step / 10));
            Thread.Sleep(20);
        }
        PostMessage(window, LeftUp, IntPtr.Zero, Place(window, x, toY));
        Thread.Sleep(30);
    }

    public static void Scroll(IntPtr window, int x, int y, int notches)
    {
        double scale = Scale(window);
        Point point = new Point { X = (int)(x * scale), Y = (int)(y * scale) };
        ClientToScreen(window, ref point);
        PostMessage(window, Wheel, (IntPtr)((notches * 120) << 16), Pack(point.X, point.Y));
        Thread.Sleep(20);
    }

    public static void Key(IntPtr window, int key)
    {
        PostMessage(window, KeyDown, (IntPtr)key, (IntPtr)1);
        PostMessage(window, KeyUp, (IntPtr)key, (IntPtr)unchecked((int)0xC0000001));
        Thread.Sleep(30);
    }

    public static void Type(IntPtr window, string text)
    {
        foreach (char letter in text) PostMessage(window, Character, (IntPtr)letter, (IntPtr)1);
        Thread.Sleep(50);
    }

    public static Bitmap Picture(IntPtr window)
    {
        const uint wholeContent = 2;
        Rect outer, inner;
        GetWindowRect(window, out outer);
        GetClientRect(window, out inner);
        Point corner = new Point();
        ClientToScreen(window, ref corner);

        using (Bitmap whole = new Bitmap(outer.Right - outer.Left, outer.Bottom - outer.Top))
        {
            using (Graphics canvas = Graphics.FromImage(whole))
            {
                IntPtr handle = canvas.GetHdc();
                PrintWindow(window, handle, wholeContent);
                canvas.ReleaseHdc(handle);
            }
            Rectangle content = new Rectangle(corner.X - outer.Left, corner.Y - outer.Top, inner.Right, inner.Bottom);
            return whole.Clone(content, whole.PixelFormat);
        }
    }
}

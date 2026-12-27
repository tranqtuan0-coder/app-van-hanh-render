"""Giả đường tới database ở xa để đo tốc độ (docs/quy-trinh-repo.md mục 5.1).

    python3 examples/mang_xa.py [trễ mỗi chiều, giây = 0.1] [cổng Postgres = 5432] [cổng mở = 5434]

rồi chạy app với DATABASE_URL trỏ về 127.0.0.1:<cổng mở>. Trễ 0.1 mỗi chiều = 200 ms một lượt hỏi.
"""
import asyncio
import sys

A = sys.argv[1:]
TRE = float(A[0]) if A else 0.1
DICH = int(A[1]) if len(A) > 1 else 5432
MO = int(A[2]) if len(A) > 2 else 5434


async def chuyen(doc, ghi):
    cho = asyncio.Queue()
    gio = asyncio.get_running_loop().time

    async def ra():
        while True:
            luc, b = await cho.get()
            await asyncio.sleep(max(0, luc - gio()))
            if b is None:
                break
            ghi.write(b)
            await ghi.drain()
        ghi.close()

    viec = asyncio.create_task(ra())
    try:
        while b := await doc.read(65536):
            cho.put_nowait((gio() + TRE, b))
    except OSError:
        pass
    cho.put_nowait((gio(), None))
    await asyncio.gather(viec, return_exceptions=True)


async def moi(doc, ghi):
    doc2, ghi2 = await asyncio.open_connection("127.0.0.1", DICH)
    await asyncio.gather(chuyen(doc, ghi2), chuyen(doc2, ghi))


async def main():
    async with await asyncio.start_server(moi, "127.0.0.1", MO) as s:
        print(f"127.0.0.1:{MO} -> 127.0.0.1:{DICH}, trễ {TRE * 2000:.0f} ms mỗi lượt")
        await s.serve_forever()


asyncio.run(main())

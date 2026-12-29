import asyncio
import json
from pathlib import Path

import aiohttp

base = "http://127.0.0.1:" + Path("port").read_text()
config = json.loads(Path("config.json").read_text())


async def page(client, item, number):
    for attempt in range(2):
        try:
            async with client.get(
                f"{base}/{item}/{number}/{attempt}", allow_redirects=False
            ) as response:
                if response.status == 404:
                    return -1, attempt
                if response.status == 200:
                    try:
                        data = await response.json(content_type=None)
                        if (
                            data["id"] == item
                            and data["page"] == number
                            and type(data["value"]) is int
                        ):
                            return data["value"], attempt
                    except (ValueError, KeyError, TypeError):
                        pass
                    return -1, attempt
        except (aiohttp.ClientError, asyncio.TimeoutError):
            pass
        if not attempt:
            await asyncio.sleep(0.002)
    return -1, 1


async def fetch(client, item):
    first, retries = await page(client, item, 1)
    if first < 0:
        return first, retries
    second, additional = await page(client, item, 2)
    return (first + second if second >= 0 else -1), retries + additional


async def main():
    total = retries = failed = 0
    limit = config["limit"]
    connector = aiohttp.TCPConnector(limit=limit, force_close=True)
    async with aiohttp.ClientSession(
        connector=connector, timeout=aiohttp.ClientTimeout(total=1)
    ) as client:
        # Pinned 3.14.3 retries GET disconnects before the caller can count them.
        # The fixture verifies the exact wire trace even if this private flag changes.
        client._retry_connection = False
        for offset in range(0, config["count"], limit):
            items = range(offset, min(config["count"], offset + limit))
            for value, attempts in await asyncio.gather(
                *(fetch(client, item) for item in items)
            ):
                retries += attempts
                if value < 0:
                    failed += 1
                else:
                    total += value
    print(json.dumps(dict(failed=failed, total=total, retries=retries)))


asyncio.run(main())

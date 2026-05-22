import asyncio
import typing as t

from ._restic_reaper import ResticReaperError
from ._restic_reaper import wipe_repository as _wipe_repository


class S3Config(t.TypedDict):
    bucket: str
    endpoint: str
    access_key_id: str
    secret_access_key: str
    region: t.NotRequired[str]
    root: t.NotRequired[str]


class SwiftConfig(t.TypedDict):
    endpoint: str
    container: str
    token: str
    root: t.NotRequired[str]


class SftpConfig(t.TypedDict):
    endpoint: str
    user: str
    key: str
    root: t.NotRequired[str]
    known_hosts_strategy: t.NotRequired[str]
    enable_copy: t.NotRequired[bool]


class LocalConfig(t.TypedDict):
    root: str
    atomic_write_dir: t.NotRequired[str]


BackendConfig = S3Config | SwiftConfig | SftpConfig | LocalConfig


async def wipe_repository(
    dry: bool = False,
    **config: BackendConfig,
):
    return await _wipe_repository(
        config,
        dry=dry,
    )


def wipe_repository_sync(
    dry: bool = False,
    **config: BackendConfig,
):
    return asyncio.run(wipe_repository(dry=dry, **config))


__all__ = [
    "BackendConfig",
    "LocalConfig",
    "ResticReaperError",
    "S3Config",
    "SftpConfig",
    "SwiftConfig",
    "wipe_repository",
    "wipe_repository_sync",
]

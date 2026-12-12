//! Who owns a file, on Unix: the guard every reader of a shared directory
//! (the daemon's archive, `disclose`'s archive scan) runs before it trusts
//! a file another local user could have planted there.

/// The effective uid, read without unsafe code: a socket the process just
/// created is owned by it, and `fstat` on it reports that owner.
pub(crate) fn current_euid() -> std::io::Result<u32> {
    use std::os::unix::fs::MetadataExt as _;
    let (socket, _peer) = std::os::unix::net::UnixStream::pair()?;
    let file = std::fs::File::from(std::os::fd::OwnedFd::from(socket));
    Ok(file.metadata()?.uid())
}

/// Whether this process owns the file `meta` describes.
pub(crate) fn owned(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    current_euid().is_ok_and(|uid| meta.uid() == uid)
}

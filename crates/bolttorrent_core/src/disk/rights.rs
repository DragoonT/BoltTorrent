//! Issue #149: the rights of a moved file on NTFS. A file keeps those it inherited in its old folder when it is
//! renamed into another one, where a copy would have those of the new folder. So it gets them here, when it had
//! none of its own.
//!
//! What it is to have is worked out first and looked at, then written to this one file, by its handle: no
//! folder, no link that is followed, not the owner, not the audit part. It stays as it is
//! * with a right of its own (not inherited), or cut off from its folder's (protected);
//! * with a second name (a hard link): the rights are the file's, and would change for the other name too;
//! * when the new folder hands nothing down, or not enough for BoltTorrent itself to read, write and delete it;
//! * on a drive without rights (FAT, exFAT), and on a network share: who we are there is not known here.

use std::{
    ffi::c_void,
    fs::{File, OpenOptions},
    io::{Error, Result},
    os::windows::{
        fs::OpenOptionsExt as _,
        io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
    },
    path::Path,
    ptr::{null, null_mut},
};

use windows_sys::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, HANDLE},
    Security::{
        ACE_HEADER, ACL, AccessCheck, CreatePrivateObjectSecurityEx, DACL_SECURITY_INFORMATION,
        DestroyPrivateObjectSecurity, DuplicateToken, GENERIC_MAPPING, GROUP_SECURITY_INFORMATION, GetAce,
        GetKernelObjectSecurity, GetSecurityDescriptorControl, GetSecurityDescriptorDacl, INHERITED_ACE,
        InitializeSecurityDescriptor, OWNER_SECURITY_INFORMATION, PRIVILEGE_SET, PSECURITY_DESCRIPTOR,
        SE_DACL_AUTO_INHERIT_REQ, SE_DACL_AUTO_INHERITED, SE_DACL_PROTECTED, SECURITY_DESCRIPTOR,
        SEF_AVOID_OWNER_CHECK, SEF_AVOID_PRIVILEGE_CHECK, SEF_DACL_AUTO_INHERIT, SecurityIdentification,
        SetKernelObjectSecurity, SetSecurityDescriptorControl, SetSecurityDescriptorDacl, TOKEN_DUPLICATE,
        TOKEN_QUERY,
    },
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ALL_ACCESS, FILE_ATTRIBUTE_DIRECTORY, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
        FILE_READ_ATTRIBUTES, FILE_REMOTE_PROTOCOL_INFO, FileRemoteProtocolInfo, GetFileInformationByHandle,
        GetFileInformationByHandleEx, GetVolumeInformationByHandleW, READ_CONTROL, WRITE_DAC,
    },
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

const MAPPING: GENERIC_MAPPING = GENERIC_MAPPING {
    GenericRead: FILE_GENERIC_READ,
    GenericWrite: FILE_GENERIC_WRITE,
    GenericExecute: FILE_GENERIC_EXECUTE,
    GenericAll: FILE_ALL_ACCESS,
};

fn done(ok: i32) -> Result<()> {
    if ok == 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

/// Gives a file that was just renamed from `src` to `dst` the rights of its new folder (above). Says whether
/// they changed. Waits for the disk.
pub(crate) fn take_rights_of_folder(src: &Path, dst: &Path) -> Result<bool> {
    let Some(folder) = dst.parent().filter(|new| src.parent() != Some(new)) else {
        return Ok(false);
    };
    let file = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(dst)?;
    if !has_rights_to_give(&file)? {
        return Ok(false);
    }
    // Neither is reading or writing: a program that holds the file for itself is not in the way.
    let file = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES | READ_CONTROL | WRITE_DAC)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(dst)?;
    let has = Descriptor::of(&file, DACL_SECURITY_INFORMATION)?;
    if !has.all_inherited()? {
        return Ok(false);
    }
    let owner = Descriptor::of(&file, OWNER_SECURITY_INFORMATION | GROUP_SECURITY_INFORMATION)?;
    let folder = OpenOptions::new()
        .access_mode(READ_CONTROL)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(folder)?;
    let folder = Descriptor::of(
        &folder,
        OWNER_SECURITY_INFORMATION | GROUP_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
    )?;
    let us = our_token()?;
    let new = Made::in_folder(&folder, &owner, &us)?;
    // Nothing handed down: Windows would write rights of the file's own, or none at all.
    if !all_inherited(new.0)? {
        return Ok(false);
    }
    if !lets_us_in(new.0, &us)? {
        tracing::debug!("{} keeps its rights: those of its new folder would shut BoltTorrent out", dst.display());
        return Ok(false);
    }
    let dacl = dacl_of(new.0)?;
    // SAFETY: both lists are live, and each is as long as it says.
    if unsafe { bytes_of(dacl_of(has.ptr())?) == bytes_of(dacl) } {
        return Ok(false);
    }
    let mut set = SECURITY_DESCRIPTOR::default();
    let ptr: PSECURITY_DESCRIPTOR = (&raw mut set).cast();
    let inherited = SE_DACL_AUTO_INHERITED | SE_DACL_AUTO_INHERIT_REQ;
    // SAFETY: `set` is a whole descriptor of ours, `dacl` lives in `new` until the end, the handle is live.
    unsafe {
        done(InitializeSecurityDescriptor(ptr, 1))?;
        done(SetSecurityDescriptorDacl(ptr, 1, dacl, 0))?;
        done(SetSecurityDescriptorControl(ptr, inherited, inherited))?;
        done(SetKernelObjectSecurity(file.as_raw_handle(), DACL_SECURITY_INFORMATION, ptr))?;
    }
    Ok(true)
}

/// A file with one name on a drive of this computer that keeps rights.
fn has_rights_to_give(file: &File) -> Result<bool> {
    /// winnt.h
    const FILE_PERSISTENT_ACLS: u32 = 8;
    let handle = file.as_raw_handle();
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    let mut remote = FILE_REMOTE_PROTOCOL_INFO::default();
    let mut flags = 0;
    // SAFETY: the handle is live and everything written to is ours, with its size.
    unsafe {
        done(GetFileInformationByHandle(handle, &mut info))?;
        done(GetVolumeInformationByHandleW(
            handle, null_mut(), 0, null_mut(), null_mut(), &mut flags, null_mut(), 0,
        ))?;
        // Answered only for a share.
        let on_a_share = GetFileInformationByHandleEx(
            handle,
            FileRemoteProtocolInfo,
            (&raw mut remote).cast(),
            size_of::<FILE_REMOTE_PROTOCOL_INFO>() as u32,
        ) != 0;
        Ok(info.nNumberOfLinks == 1
            && info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0
            && flags & FILE_PERSISTENT_ACLS != 0
            && !on_a_share)
    }
}

/// A security descriptor as Windows gives it, in one piece.
struct Descriptor(Vec<u64>);

impl Descriptor {
    fn of(file: &File, what: u32) -> Result<Self> {
        let mut buf = vec![0u64; 64];
        loop {
            let (size, mut needed) = ((buf.len() * 8) as u32, 0);
            // SAFETY: the handle is live and `buf` has the size given.
            let ok = unsafe {
                GetKernelObjectSecurity(file.as_raw_handle(), what, buf.as_mut_ptr().cast(), size, &mut needed)
            };
            if ok != 0 {
                return Ok(Self(buf));
            }
            let e = Error::last_os_error();
            if e.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) || needed <= size {
                return Err(e);
            }
            buf = vec![0; (needed as usize).div_ceil(8)];
        }
    }

    fn ptr(&self) -> PSECURITY_DESCRIPTOR {
        self.0.as_ptr().cast_mut().cast()
    }

    fn all_inherited(&self) -> Result<bool> {
        all_inherited(self.ptr())
    }
}

/// The descriptor of a file made in a folder, worked out by Windows.
struct Made(PSECURITY_DESCRIPTOR);

impl Made {
    fn in_folder(folder: &Descriptor, owner: &Descriptor, token: &OwnedHandle) -> Result<Self> {
        let mut made = null_mut();
        // SAFETY: both descriptors and the token are live, `made` is freed in `drop`.
        done(unsafe {
            CreatePrivateObjectSecurityEx(
                folder.ptr(),
                owner.ptr(),
                &mut made,
                null(),
                0,
                SEF_DACL_AUTO_INHERIT | SEF_AVOID_OWNER_CHECK | SEF_AVOID_PRIVILEGE_CHECK,
                token.as_raw_handle(),
                &MAPPING,
            )
        })?;
        Ok(Self(made))
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        // SAFETY: made by `CreatePrivateObjectSecurityEx`, freed once.
        unsafe { DestroyPrivateObjectSecurity(&self.0) };
    }
}

/// The list of who may do what; null when there is none, which lets everybody in.
fn dacl_of(descriptor: PSECURITY_DESCRIPTOR) -> Result<*const ACL> {
    let (mut present, mut dacl, mut by_default) = (0, null_mut(), 0);
    // SAFETY: every caller has a live descriptor; the rest is ours.
    done(unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut by_default) })?;
    Ok(if present == 0 { null() } else { dacl })
}

/// SAFETY: `dacl` is a live list, or null.
unsafe fn bytes_of<'a>(dacl: *const ACL) -> &'a [u8] {
    if dacl.is_null() {
        return &[];
    }
    // SAFETY: the list says how long it is.
    unsafe { std::slice::from_raw_parts(dacl.cast(), usize::from((*dacl).AclSize)) }
}

/// There are rights, each comes from a folder above, and nothing keeps those out.
fn all_inherited(descriptor: PSECURITY_DESCRIPTOR) -> Result<bool> {
    let (mut control, mut revision) = (0, 0);
    // SAFETY: every caller has a live descriptor; the rest is ours.
    done(unsafe { GetSecurityDescriptorControl(descriptor, &mut control, &mut revision) })?;
    let dacl = dacl_of(descriptor)?;
    if dacl.is_null() || control & SE_DACL_PROTECTED != 0 {
        return Ok(false);
    }
    // SAFETY: the list is live and not null.
    let count = u32::from(unsafe { (*dacl).AceCount });
    for i in 0..count {
        let mut ace: *mut c_void = null_mut();
        // SAFETY: as above; what comes back lies in the list and begins with its header.
        let flags = unsafe {
            done(GetAce(dacl, i, &mut ace))?;
            (*ace.cast::<ACE_HEADER>()).AceFlags
        };
        if u32::from(flags) & INHERITED_ACE == 0 {
            return Ok(false);
        }
    }
    Ok(count > 0)
}

/// Who BoltTorrent runs as, in the form `AccessCheck` wants.
fn our_token() -> Result<OwnedHandle> {
    let (mut own, mut copy): (HANDLE, HANDLE) = (null_mut(), null_mut());
    // SAFETY: each handle is closed once, by its owner.
    unsafe {
        done(OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE, &mut own))?;
        let own = OwnedHandle::from_raw_handle(own);
        done(DuplicateToken(own.as_raw_handle(), SecurityIdentification, &mut copy))?;
        Ok(OwnedHandle::from_raw_handle(copy))
    }
}

fn lets_us_in(descriptor: PSECURITY_DESCRIPTOR, us: &OwnedHandle) -> Result<bool> {
    let wanted = FILE_GENERIC_READ | FILE_GENERIC_WRITE | DELETE;
    let mut privileges = [PRIVILEGE_SET::default(); 4];
    let (mut size, mut granted, mut yes) = (size_of_val(&privileges) as u32, 0, 0);
    // SAFETY: the descriptor has an owner and a group (`Made::in_folder`), the token is live, the rest is ours.
    done(unsafe {
        AccessCheck(
            descriptor,
            us.as_raw_handle(),
            wanted,
            &MAPPING,
            privileges.as_mut_ptr(),
            &mut size,
            &mut granted,
            &mut yes,
        )
    })?;
    Ok(yes != 0 && granted & wanted == wanted)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Authorization::{
            ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        },
    };

    /// What `icacls` shows, in the short form of Windows: `D:AI(A;ID;FA;;;SY)…`.
    pub fn told(path: &Path, what: u32) -> String {
        let file = OpenOptions::new()
            .access_mode(READ_CONTROL)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .unwrap();
        let descriptor = Descriptor::of(&file, what).unwrap();
        let mut text = null_mut();
        // SAFETY: the descriptor is live, the text ends with a 0 and is freed once.
        unsafe {
            let ok = ConvertSecurityDescriptorToStringSecurityDescriptorW(
                descriptor.ptr(), 1, what, &mut text, null_mut(),
            );
            done(ok).unwrap();
            let len = (0..).take_while(|i| *text.add(*i) != 0).count();
            let told = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
            LocalFree(text.cast());
            told
        }
    }

    pub fn rights(path: &Path) -> String {
        told(path, DACL_SECURITY_INFORMATION)
    }

    pub fn give(path: &Path, rights: &str) {
        let text: Vec<u16> = rights.encode_utf16().chain([0]).collect();
        let file = OpenOptions::new()
            .access_mode(READ_CONTROL | WRITE_DAC)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .unwrap();
        let mut made = null_mut();
        // SAFETY: the text ends with a 0, the handle is live, what was made is freed once.
        unsafe {
            done(ConvertStringSecurityDescriptorToSecurityDescriptorW(text.as_ptr(), 1, &mut made, null_mut())).unwrap();
            let set = SetKernelObjectSecurity(file.as_raw_handle(), DACL_SECURITY_INFORMATION, made);
            let set = done(set);
            LocalFree(made);
            set.unwrap();
        }
    }

    /// Two folders on one drive: `private` for us and the system, `shared` for everybody to read as well. Written
    /// as `icacls` and Explorer do (`ARAI`): only from such a folder do rights come marked as inherited.
    pub fn two_folders(root: &Path) -> (std::path::PathBuf, std::path::PathBuf, String) {
        let owner = told(root, OWNER_SECURITY_INFORMATION);
        let us = owner.strip_prefix("O:").unwrap().to_owned();
        let ours = format!("D:PARAI(A;OICI;FA;;;{us})(A;OICI;FA;;;SY)");
        let (private, shared) = (root.join("private"), root.join("shared"));
        for (folder, rights) in [(&private, ours.clone()), (&shared, format!("{ours}(A;OICI;FR;;;WD)"))] {
            std::fs::create_dir(folder).unwrap();
            give(folder, &rights);
        }
        (private, shared, us)
    }

    fn made_in(folder: &Path, name: &str) -> std::path::PathBuf {
        let file = folder.join(name);
        std::fs::write(&file, b"data").unwrap();
        file
    }

    fn moved(from: &Path, to: &Path) -> bool {
        crate::disk::rename_noreplace(from, to).unwrap();
        let changed = take_rights_of_folder(from, to).unwrap();
        assert_eq!(std::fs::read(to).unwrap(), b"data", "still ours to read");
        changed
    }

    #[test]
    fn a_moved_file_has_the_rights_of_a_file_made_in_its_new_folder() {
        let dir = tempfile::tempdir().unwrap();
        let (private, shared, _) = two_folders(dir.path());
        for (from, to) in [(&private, &shared), (&shared, &private)] {
            let (file, new) = (made_in(from, "a"), to.join("a"));
            let owner = told(&file, OWNER_SECURITY_INFORMATION | GROUP_SECURITY_INFORMATION);
            let usual = rights(&made_in(to, "usual"));
            assert_ne!(rights(&file), usual);
            assert!(moved(&file, &new));
            assert_eq!(rights(&new), usual);
            assert_eq!(told(&new, OWNER_SECURITY_INFORMATION | GROUP_SECURITY_INFORMATION), owner);
            // It follows its folder from now on, and a second time there is nothing to do.
            assert!(!take_rights_of_folder(&file, &new).unwrap());
            assert_eq!(rights(&new).contains(";WD)"), to == &shared);
            std::fs::remove_file(&new).unwrap();
        }
    }

    #[test]
    fn a_file_with_rights_of_its_own_is_left_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let (private, shared, us) = two_folders(dir.path());
        let own = [
            // one right given by hand beside the inherited ones
            format!("D:AI(A;;FR;;;BU)(A;ID;FA;;;{us})(A;ID;FA;;;SY)"),
            // cut off from its folder, though all of it says it came from there
            format!("D:PAI(A;ID;FA;;;{us})(A;ID;FA;;;SY)"),
            format!("D:P(A;;FA;;;{us})"),
        ];
        for own in own {
            let file = made_in(&private, "own");
            give(&file, &own);
            let before = rights(&file);
            let new = shared.join("own");
            assert!(!moved(&file, &new), "{own}");
            assert_eq!(rights(&new), before);
            std::fs::remove_file(&new).unwrap();
        }
    }

    #[test]
    fn a_rename_in_one_folder_and_a_second_name_change_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (private, shared, _) = two_folders(dir.path());
        // moved by hand before, so its rights are not those of the folder it is in
        let file = made_in(&private, "a");
        std::fs::rename(&file, shared.join("a")).unwrap();
        let before = rights(&shared.join("a"));
        assert!(!moved(&shared.join("a"), &shared.join("b")));
        assert_eq!(rights(&shared.join("b")), before);

        // the other name is in a folder that has nothing to do with the torrent
        let file = made_in(&private, "linked");
        std::fs::hard_link(&file, private.join("other name")).unwrap();
        let before = rights(&file);
        assert!(!moved(&file, &shared.join("linked")));
        assert_eq!(rights(&private.join("other name")), before);
    }

    #[test]
    fn nobody_is_locked_out_of_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let (private, _, us) = two_folders(dir.path());
        for (name, rights_there) in [
            // hands nothing down
            ("bare", format!("D:P(A;;FA;;;{us})")),
            // only to somebody else, or for us only to read
            ("theirs", format!("D:PARAI(A;;FA;;;{us})(A;OICI;FA;;;SY)")),
            ("to read", format!("D:PARAI(A;;FA;;;{us})(A;OICI;FA;;;SY)(A;OICI;FR;;;{us})")),
        ] {
            let folder = dir.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            give(&folder, &rights_there);
            let file = made_in(&private, name);
            let before = rights(&file);
            assert!(!moved(&file, &folder.join(name)), "{name}");
            assert_eq!(rights(&folder.join(name)), before);
        }
        // "Whoever made it" is the owner of the file.
        let folder = dir.path().join("makers");
        std::fs::create_dir(&folder).unwrap();
        give(&folder, &format!("D:PARAI(A;OICI;FA;;;{us})(A;OICIIO;FA;;;CO)(A;OICI;FR;;;WD)"));
        let usual = rights(&made_in(&folder, "usual"));
        assert!(moved(&made_in(&private, "a"), &folder.join("a")));
        assert_eq!(rights(&folder.join("a")), usual);
    }

    #[test]
    fn a_file_held_open_and_a_link_to_a_file_elsewhere() {
        let dir = tempfile::tempdir().unwrap();
        let (private, shared, _) = two_folders(dir.path());
        // Held for itself by a program, which lets it be renamed.
        let file = made_in(&private, "held");
        let holds = OpenOptions::new().read(true).share_mode(4).open(&file).unwrap();
        crate::disk::rename_noreplace(&file, &shared.join("held")).unwrap();
        assert!(take_rights_of_folder(&file, &shared.join("held")).unwrap());
        drop(holds);
        assert_eq!(rights(&shared.join("held")), rights(&made_in(&shared, "usual")));

        let outside = made_in(&private, "outside");
        let before = rights(&outside);
        let link = private.join("link");
        // Needs a right that not every user has.
        if std::os::windows::fs::symlink_file(&outside, &link).is_ok() {
            crate::disk::rename_noreplace(&link, &shared.join("link")).unwrap();
            take_rights_of_folder(&link, &shared.join("link")).unwrap();
            assert_eq!(rights(&outside), before);
        }
        // Gone meanwhile: an error for the log.
        assert!(take_rights_of_folder(&link, &shared.join("nothing")).is_err());
    }
}

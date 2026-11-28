use windows::core::{w, GUID, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, CM_Get_Device_ID_ListW, CM_Get_Device_ID_List_SizeW,
    CM_Locate_DevNodeW, CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT,
    CM_LOCATE_DEVNODE_NORMAL, CR_BUFFER_SMALL, CR_SUCCESS,
};
use windows::Win32::Devices::Properties::{
    DEVPROPKEY, DEVPROPTYPE, DEVPROP_TYPE_BYTE, DEVPROP_TYPE_STRING,
};

const DEVPKEY_BLUETOOTH_BATTERY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104EA319_6EE2_4701_BD47_8DDBF425BBE5),
    pid: 2,
};

const DEVPKEY_NAME: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0xB725F130_47EF_101A_A5F1_02608C9EEBAC),
    pid: 10,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothHeadset {
    pub name: String,
    pub battery_percent: u8,
}

pub fn poll_connected_headset() -> Option<BluetoothHeadset> {
    let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    let mut list_len = 0u32;
    let cr = unsafe { CM_Get_Device_ID_List_SizeW(&mut list_len, w!("BTHENUM"), flags) };
    if cr != CR_SUCCESS || list_len <= 1 {
        return None;
    }

    let mut id_buf = vec![0u16; list_len as usize];
    let cr = unsafe { CM_Get_Device_ID_ListW(w!("BTHENUM"), &mut id_buf, flags) };
    if cr != CR_SUCCESS {
        return None;
    }

    let mut offset = 0usize;
    while offset < id_buf.len() {
        let Some(rel_end) = id_buf[offset..].iter().position(|&c| c == 0) else {
            break;
        };
        if rel_end == 0 {
            break;
        }
        let id_slice = &id_buf[offset..=offset + rel_end];
        offset += rel_end + 1;

        let mut devinst = 0u32;
        let cr = unsafe {
            CM_Locate_DevNodeW(
                &mut devinst,
                PCWSTR(id_slice.as_ptr()),
                CM_LOCATE_DEVNODE_NORMAL,
            )
        };
        if cr != CR_SUCCESS {
            continue;
        }

        let Some(battery_percent) = read_battery_byte(devinst) else {
            continue;
        };
        let name = read_devnode_name(devinst).unwrap_or_else(|| "Bluetooth Audio".to_string());
        return Some(BluetoothHeadset {
            name,
            battery_percent,
        });
    }

    None
}

fn read_battery_byte(devinst: u32) -> Option<u8> {
    let mut prop_type = DEVPROPTYPE(0);
    let mut value = [0u8; 4];
    let mut size = value.len() as u32;
    let cr = unsafe {
        CM_Get_DevNode_PropertyW(
            devinst,
            &DEVPKEY_BLUETOOTH_BATTERY,
            &mut prop_type,
            Some(value.as_mut_ptr()),
            &mut size,
            0,
        )
    };
    if cr == CR_SUCCESS && prop_type == DEVPROP_TYPE_BYTE && size >= 1 && value[0] <= 100 {
        Some(value[0])
    } else {
        None
    }
}

fn read_devnode_name(devinst: u32) -> Option<String> {
    let mut prop_type = DEVPROPTYPE(0);
    let mut size = 0u32;
    let cr = unsafe {
        CM_Get_DevNode_PropertyW(
            devinst,
            &DEVPKEY_NAME,
            &mut prop_type,
            None,
            &mut size,
            0,
        )
    };
    if (cr != CR_BUFFER_SMALL && cr != CR_SUCCESS) || size < 2 {
        return None;
    }

    let mut raw = vec![0u8; size as usize];
    let cr = unsafe {
        CM_Get_DevNode_PropertyW(
            devinst,
            &DEVPKEY_NAME,
            &mut prop_type,
            Some(raw.as_mut_ptr()),
            &mut size,
            0,
        )
    };
    if cr != CR_SUCCESS || prop_type != DEVPROP_TYPE_STRING {
        return None;
    }

    let wide: Vec<u16> = raw
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .take_while(|&c| c != 0)
        .collect();
    let trimmed = String::from_utf16_lossy(&wide).trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

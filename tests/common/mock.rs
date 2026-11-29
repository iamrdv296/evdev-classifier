use evdev::{
    AbsoluteAxisCode, AttributeSet, BusType, InputId, KeyCode, PropType, RelativeAxisCode,
};
use evdev_classifier::DeviceInfo;

pub struct Mock {
    keys: Option<AttributeSet<KeyCode>>,
    rel: Option<AttributeSet<RelativeAxisCode>>,
    abs: Option<AttributeSet<AbsoluteAxisCode>>,
    props: AttributeSet<PropType>,
    input_id: InputId,
}

impl Mock {
    pub fn new() -> Self {
        Self {
            keys: None,
            rel: None,
            abs: None,
            props: AttributeSet::new(),
            input_id: InputId::new(BusType::BUS_USB, 0, 0, 0), // BUS USB is just an example, since there's no default value for testing.
        }
    }

    pub fn from(
        keys: Option<AttributeSet<KeyCode>>,
        rel: Option<AttributeSet<RelativeAxisCode>>,
        abs: Option<AttributeSet<AbsoluteAxisCode>>,
        props: AttributeSet<PropType>,
        input_id: InputId,
    ) -> Self {
        Self {
            keys,
            rel,
            abs,
            props,
            input_id,
        }
    }

    pub fn keys(mut self, keys: &[KeyCode]) -> Self {
        let set = self.keys.get_or_insert_with(AttributeSet::new);
        for &key in keys {
            set.insert(key);
        }
        self
    }

    pub fn rel(mut self, axes: &[RelativeAxisCode]) -> Self {
        let set = self.rel.get_or_insert_with(AttributeSet::new);
        for &axis in axes {
            set.insert(axis);
        }
        self
    }

    pub fn abs(mut self, axes: &[AbsoluteAxisCode]) -> Self {
        let set = self.abs.get_or_insert_with(AttributeSet::new);
        for &axis in axes {
            set.insert(axis);
        }
        self
    }

    pub fn props(mut self, properties: &[PropType]) -> Self {
        for &property in properties {
            self.props.insert(property);
        }
        self
    }
}

impl DeviceInfo for Mock {
    fn name(&self) -> Option<&str> {
        Some("mock")
    }

    fn supported_keys(&self) -> Option<&evdev::AttributeSetRef<KeyCode>> {
        self.keys.as_deref()
    }

    fn supported_relative_axes(&self) -> Option<&evdev::AttributeSetRef<RelativeAxisCode>> {
        self.rel.as_deref()
    }

    fn supported_absolute_axes(&self) -> Option<&evdev::AttributeSetRef<AbsoluteAxisCode>> {
        self.abs.as_deref()
    }

    fn properties(&self) -> &evdev::AttributeSetRef<PropType> {
        &self.props
    }

    fn input_id(&self) -> InputId {
        self.input_id.clone()
    }
}

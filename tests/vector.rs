// The implementation of `vector_type!` should not rely on anything in the prelude
#![no_implicit_prelude]

extern crate vector_type;
extern crate core;

use vector_type::vector_type;

vector_type!{
  struct Vector;

  enum VectorField as u8;

  abstract {
    x: X,
    y: Y,
    z: Z
  }
}

const _: () = {
  core::assert!(VectorField::VARIANTS_COUNT == 3);
};

#[test]
fn main() {
  let mut value: Vector<usize> = Vector { x: 1, y: 2, z: 3 };

  core::assert_eq!(*value.get(VectorField::X), 1);
  core::assert_eq!(*value.get(VectorField::Y), 2);
  core::assert_eq!(*value.get(VectorField::Z), 3);

  let mut value_array = [1, 2, 3];
  core::assert_eq!(value.into_array(), value_array);
  core::assert_eq!(value.as_array_ref(), &value_array);
  core::assert_eq!(value.as_array_ref_mut(), &mut value_array);
  core::assert_eq!(value.as_slice(), &value_array);
  core::assert_eq!(value.as_slice_mut(), &mut value_array);

  value[VectorField::X] *= 2;
  value[VectorField::Y] *= 2;
  value[VectorField::Z] *= 2;

  core::assert_eq!(value.into_array(), [2, 4, 6]);

  let mut value = value.zip(Vector::splat('a'));

  core::assert_eq!(*value.get(VectorField::X), (2, 'a'));
  core::assert_eq!(*value.get(VectorField::Y), (4, 'a'));
  core::assert_eq!(*value.get(VectorField::Z), (6, 'a'));

  let mut value_array = [(2, 'a'), (4, 'a'), (6, 'a')];
  core::assert_eq!(value.into_array(), value_array);
  core::assert_eq!(value.as_array_ref(), &value_array);
  core::assert_eq!(value.as_array_ref_mut(), &mut value_array);
  core::assert_eq!(value.as_slice(), &value_array);
  core::assert_eq!(value.as_slice_mut(), &mut value_array);
}

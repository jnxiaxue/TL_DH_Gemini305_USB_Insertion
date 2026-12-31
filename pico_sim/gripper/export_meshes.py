"""Export assembly instances from DH-pge-50-26.STEP using cadquery-ocp and NumPy."""

from pathlib import Path
import hashlib
import struct

import numpy as np
from OCP.BRep import BRep_Builder
from OCP.BRepBndLib import BRepBndLib
from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
from OCP.BRepMesh import BRepMesh_IncrementalMesh
from OCP.Bnd import Bnd_Box
from OCP.gp import gp_Trsf
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader
from OCP.StlAPI import StlAPI_Writer
from OCP.TopAbs import TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS_Compound, TopoDS_Iterator

DIRECTORY = Path(__file__).resolve().parent
SOURCE = DIRECTORY.parents[1] / "PGE-50-26/models/DH-pge-50-26.STEP"


def instances(shape):
    iterator = TopoDS_Iterator(shape)
    while iterator.More():
        yield iterator.Value()
        iterator.Next()


def solids(shape):
    explorer = TopExp_Explorer(shape, TopAbs_SOLID)
    while explorer.More():
        yield explorer.Current()
        explorer.Next()


def bounds(shape):
    box = Bnd_Box()
    BRepBndLib.AddOptimal_s(shape, box, False, False)
    return np.array(box.Get()).reshape(2, 3)


def export(name, shapes, link_xyz_mm, mount_offset):
    compound = TopoDS_Compound()
    builder = BRep_Builder()
    builder.MakeCompound(compound)
    for shape in shapes:
        builder.Add(compound, shape)
    # CAD +X becomes link +X, CAD -Z becomes link +Y, and CAD +Y becomes link +Z.
    # Mesh coordinates are relative to the chosen link frame and converted to metres.
    transform = gp_Trsf()
    transform.SetValues(0.001, 0, 0, -0.001 * link_xyz_mm[0],
                        0, 0, -0.001, 0.001 * (mount_offset[2] - link_xyz_mm[1]),
                        0, 0.001, 0, -0.001 * (mount_offset[1] + link_xyz_mm[2]))
    mesh = BRepBuilderAPI_Transform(compound, transform, True).Shape()
    # 0.08 mm linear tolerance preserves the mounting and pad geometry.
    BRepMesh_IncrementalMesh(mesh, 0.00008, False, 0.21, False)
    writer = StlAPI_Writer()
    writer.ASCIIMode = False
    output = DIRECTORY / "meshes" / f"{name}.stl"
    if not writer.Write(mesh, str(output)):
        raise RuntimeError(f"Could not write {output}")
    with output.open("rb") as stream:
        stream.seek(80)
        triangles, = struct.unpack("<I", stream.read(4))
    print(f"{output.name}: {triangles} triangles")


def main():
    if hashlib.sha256(SOURCE.read_bytes()).hexdigest() != (
        "98d3de900a343c9854d8c89d7a5cd11e488cdef773a737e69235737fdec83976"
    ):
        raise RuntimeError("STEP file changed. Verify the carriage groups and joint limits before export.")
    reader = STEPControl_Reader()
    if reader.ReadFile(str(SOURCE)) != IFSelect_RetDone or not reader.TransferRoots():
        raise RuntimeError(f"Could not import {SOURCE}")
    body, left_pad, right_pad, inner_flange, outer_flange = instances(reader.OneShape())
    body_solids = list(solids(body))
    flange_bounds = bounds(inner_flange)
    left_bounds, right_bounds = bounds(left_pad), bounds(right_pad)
    if (len(body_solids) != 39 or not np.allclose(flange_bounds[1] - flange_bounds[0], [65, 10, 65])
            or not np.allclose([left_bounds[1, 0], right_bounds[0, 0]], [-8.9, 8.9])):
        raise RuntimeError("Assembly geometry differs from the source used to configure this model")

    mount = [0.0, flange_bounds[0, 1], flange_bounds.mean(axis=0)[2]]
    # The original STEP groups both slides and their pins with the housing.
    # In this exact file the final two sets of seven solids move with the pads.
    stationary = body_solids[:25]
    left_slider = body_solids[25:32]
    right_slider = body_solids[32:39]

    for name, shapes, origin in (
        ("flange", [inner_flange], [0, 0, 0]),
        ("flange_outer", [outer_flange], [0, 0, 0]),
        ("body", stationary, [0, 0, 17]),
        ("left_finger", [left_pad, *left_slider], [-20.5, 0, 130]),
        ("right_finger", [right_pad, *right_slider], [20.5, 0, 130]),
        ("left_pad_collision", [left_pad], [-20.5, 0, 130]),
        ("right_pad_collision", [right_pad], [20.5, 0, 130]),
    ):
        export(name, shapes, origin, mount)


if __name__ == "__main__":
    main()

/**
 * Generated offline from spec/v1/openapi.yaml by scripts/generate-api.mjs.
 * Source digest (openapi.yaml + transitively referenced schemas): sha256 7e070a3eb965940dc410bde8aded0b196e50d435f07e5ec831314890c0191b0a
 * Do not edit by hand.
 */
export interface paths {
    "/projects": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Create an empty project */
        post: operations["createProject"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Read materialized project snapshot */
        get: operations["getProject"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/ops": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Apply one atomic operation batch */
        post: operations["commitOperations"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/ops/validate": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Dry-run an operation batch */
        post: operations["validateOperations"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/history": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Read operation envelopes */
        get: operations["getProjectHistory"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/part-types": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Create immutable part-type version */
        post: operations["createPartType"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/part-types/{id}/versions/{version}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Read exact part-type version */
        get: operations["getPartTypeVersion"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/footprints": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Create immutable footprint version */
        post: operations["createFootprint"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/footprints/{id}/versions/{version}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Read exact footprint version */
        get: operations["getFootprintVersion"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/parts": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Parts, resolved assets, placements, and fab state */
        get: operations["getProjectParts"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/nets": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Nets, classes, endpoints, and summary connectivity */
        get: operations["getProjectNets"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/nets/{netId}/connectivity": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Connected components and remaining endpoints */
        get: operations["getNetConnectivity"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/board": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Outline, stackup, placements, and rules */
        get: operations["getProjectBoard"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/copper": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Traces, vias, zone intents, and regions */
        get: operations["getProjectCopper"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/ratsnest": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Airwires derived from disconnected components */
        get: operations["getProjectRatsnest"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/checks": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** ERC/DRC/route/fab envelopes */
        get: operations["getProjectChecks"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/spatial": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Exact objects and bounds in a region */
        get: operations["getSpatial"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/clearance": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Nearest obstacle and legal clearance */
        get: operations["getClearance"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/copper/candidates/check": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Dry-run proposed copper geometry */
        post: operations["checkCandidates"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/render/wiring.svg": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Wiring projection */
        get: operations["getWiringSvg"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/render/board.svg": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Board projection */
        get: operations["getBoardSvg"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/export/gerber.zip": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Gerber + Excellon archive */
        get: operations["getGerberZip"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/export/bom.csv": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** BOM export */
        get: operations["getBomCsv"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/export/cpl.csv": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** CPL export */
        get: operations["getCplCsv"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/projects/{id}/lease": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Read active lease state */
        get: operations["getLease"];
        put?: never;
        /** Acquire or renew project lease */
        post: operations["acquireLease"];
        /** Release the caller-labelled lease */
        delete: operations["releaseLease"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
}
export type webhooks = Record<string, never>;
export interface components {
    schemas: {
        ErrorEnvelope: {
            error: components["schemas"]["ErrorBody"];
        };
        Name: string;
        CreateProjectRequest: {
            name: components["schemas"]["Name"];
        };
        StableId: string;
        Revision: number;
        CoordinateSystem: {
            /** @constant */
            linear_unit: "um";
            /** @constant */
            angle_unit: "mdeg";
            /** @constant */
            x_axis: "right";
            /** @constant */
            y_axis: "up";
            /** @constant */
            positive_rotation: "counter_clockwise_front_view";
            /** @constant */
            bottom_transform: "mirror_local_x_then_rotate";
        };
        Reference: string;
        AssetVersion: number;
        Digest: string;
        AssetRef: {
            id: components["schemas"]["StableId"];
            version: components["schemas"]["AssetVersion"];
            digest: components["schemas"]["Digest"];
        };
        CircuitPart: {
            id: components["schemas"]["StableId"];
            reference: components["schemas"]["Reference"];
            value: string;
            part_type: components["schemas"]["AssetRef"];
            package_variant_id: components["schemas"]["StableId"];
        };
        PinNumber: string;
        PinRef: {
            part_id: components["schemas"]["StableId"];
            pin_number: components["schemas"]["PinNumber"];
        };
        Net: {
            id: components["schemas"]["StableId"];
            name: components["schemas"]["Name"];
            net_class_id: components["schemas"]["StableId"];
            pins: components["schemas"]["PinRef"][];
        };
        PositiveLengthUm: number;
        NonNegativeLengthUm: number;
        /** @enum {string} */
        PhysicalCopperLayer: "F.Cu" | "In1.Cu" | "In2.Cu" | "B.Cu";
        NetClass: {
            id: components["schemas"]["StableId"];
            track_width_um: components["schemas"]["PositiveLengthUm"];
            clearance_um: components["schemas"]["NonNegativeLengthUm"];
            via_diameter_um: components["schemas"]["PositiveLengthUm"];
            via_drill_um: components["schemas"]["PositiveLengthUm"];
            layer_preference: components["schemas"]["PhysicalCopperLayer"][];
        };
        Circuit: {
            parts: components["schemas"]["CircuitPart"][];
            nets: components["schemas"]["Net"][];
            no_connects: components["schemas"]["PinRef"][];
            net_classes: components["schemas"]["NetClass"][];
        };
        CoordinateUm: number;
        PointUm: {
            x_um: components["schemas"]["CoordinateUm"];
            y_um: components["schemas"]["CoordinateUm"];
        };
        LineSegment: {
            /** @constant */
            kind: "line";
            to: components["schemas"]["PointUm"];
        };
        /** @enum {string} */
        ArcDirection: "cw" | "ccw";
        ArcSegment: {
            /** @constant */
            kind: "arc";
            to: components["schemas"]["PointUm"];
            center: components["schemas"]["PointUm"];
            direction: components["schemas"]["ArcDirection"];
        };
        LineOrArcSegment: components["schemas"]["LineSegment"] | components["schemas"]["ArcSegment"];
        OutlineContour: {
            id: components["schemas"]["StableId"];
            /** @enum {string} */
            kind: "outer" | "cutout";
            start: components["schemas"]["PointUm"];
            segments: components["schemas"]["LineOrArcSegment"][];
        };
        BoardOutline: {
            contours: components["schemas"]["OutlineContour"][];
        };
        StackupLayer: {
            name: components["schemas"]["PhysicalCopperLayer"];
            /** @constant */
            kind: "copper";
            thickness_um: components["schemas"]["PositiveLengthUm"];
        };
        Stackup: {
            board_thickness_um: components["schemas"]["PositiveLengthUm"];
            layers: components["schemas"]["StackupLayer"][];
        };
        NormalizedAngleMdeg: number;
        Placement: {
            part_id: components["schemas"]["StableId"];
            position: components["schemas"]["PointUm"];
            rotation_mdeg: components["schemas"]["NormalizedAngleMdeg"];
            /** @enum {string} */
            side: "F" | "B";
        };
        Trace: {
            id: components["schemas"]["StableId"];
            net_id: components["schemas"]["StableId"];
            layer: components["schemas"]["PhysicalCopperLayer"];
            width_um: components["schemas"]["PositiveLengthUm"];
            start: components["schemas"]["PointUm"];
            path: components["schemas"]["LineOrArcSegment"][];
        };
        Via: {
            id: components["schemas"]["StableId"];
            net_id: components["schemas"]["StableId"];
            position: components["schemas"]["PointUm"];
            diameter_um: components["schemas"]["PositiveLengthUm"];
            drill_um: components["schemas"]["PositiveLengthUm"];
            span: [
                "F.Cu",
                "B.Cu"
            ];
        };
        RingUm: components["schemas"]["PointUm"][];
        PolygonUm: {
            rings: components["schemas"]["RingUm"][];
        };
        ZoneThermal: {
            /** @constant */
            mode: "solid";
        } | {
            /** @constant */
            mode: "thermal";
            spoke_count: number;
            spoke_width_um: components["schemas"]["PositiveLengthUm"];
            gap_um: components["schemas"]["NonNegativeLengthUm"];
            angle_offset_mdeg: components["schemas"]["NormalizedAngleMdeg"];
        };
        ZoneIntent: {
            id: components["schemas"]["StableId"];
            net_id: components["schemas"]["StableId"];
            layer: components["schemas"]["PhysicalCopperLayer"];
            boundary: components["schemas"]["PolygonUm"];
            clearance_um: components["schemas"]["NonNegativeLengthUm"];
            priority: number;
            thermal: components["schemas"]["ZoneThermal"];
        };
        ConductiveRegion: {
            id: components["schemas"]["StableId"];
            zone_intent_id: components["schemas"]["StableId"] | null;
            net_id: components["schemas"]["StableId"];
            layer: components["schemas"]["PhysicalCopperLayer"];
            rings: components["schemas"]["RingUm"][];
        };
        Copper: {
            traces: components["schemas"]["Trace"][];
            vias: components["schemas"]["Via"][];
            zone_intents: components["schemas"]["ZoneIntent"][];
            regions: components["schemas"]["ConductiveRegion"][];
        };
        CopperRules: {
            min_track_width_um: components["schemas"]["PositiveLengthUm"];
            min_clearance_um: components["schemas"]["NonNegativeLengthUm"];
            min_edge_clearance_um: components["schemas"]["NonNegativeLengthUm"];
            min_region_width_um: components["schemas"]["PositiveLengthUm"];
        };
        ViaRules: {
            min_diameter_um: components["schemas"]["PositiveLengthUm"];
            min_drill_um: components["schemas"]["PositiveLengthUm"];
            min_annular_ring_um: components["schemas"]["NonNegativeLengthUm"];
        };
        DrillRules: {
            min_pth_drill_um: components["schemas"]["PositiveLengthUm"];
            min_npth_drill_um: components["schemas"]["PositiveLengthUm"];
            min_slot_width_um: components["schemas"]["PositiveLengthUm"];
            min_hole_to_hole_um: components["schemas"]["NonNegativeLengthUm"];
            min_copper_to_hole_um: components["schemas"]["NonNegativeLengthUm"];
            min_hole_to_edge_um: components["schemas"]["NonNegativeLengthUm"];
        };
        ExpansionUm: number;
        MaskRules: {
            min_sliver_um: components["schemas"]["NonNegativeLengthUm"];
            min_expansion_um: components["schemas"]["ExpansionUm"];
        };
        SilkRules: {
            min_width_um: components["schemas"]["PositiveLengthUm"];
            min_clearance_to_mask_um: components["schemas"]["NonNegativeLengthUm"];
        };
        PlacementRules: {
            courtyard_clearance_um: components["schemas"]["NonNegativeLengthUm"];
            component_to_edge_um: components["schemas"]["NonNegativeLengthUm"];
        };
        RuleSet: {
            copper: components["schemas"]["CopperRules"];
            vias: components["schemas"]["ViaRules"];
            drills: components["schemas"]["DrillRules"];
            mask: components["schemas"]["MaskRules"];
            silk: components["schemas"]["SilkRules"];
            placement: components["schemas"]["PlacementRules"];
        };
        Board: {
            outline: components["schemas"]["BoardOutline"];
            stackup: components["schemas"]["Stackup"];
            placements: components["schemas"]["Placement"][];
            copper: components["schemas"]["Copper"];
            rules: components["schemas"]["RuleSet"] | null;
        };
        SignedOffsetMdeg: number;
        FabPart: {
            part_id: components["schemas"]["StableId"];
            lcsc_part: string | null;
            dnp: boolean;
            rotation_offset_mdeg: components["schemas"]["SignedOffsetMdeg"];
        };
        Fab: {
            parts: components["schemas"]["FabPart"][];
            /** @constant */
            profile: "jlcpcb";
        };
        ProjectSnapshot: {
            id: components["schemas"]["StableId"];
            /** @constant */
            schema_version: 2;
            revision: components["schemas"]["Revision"];
            name: components["schemas"]["Name"];
            coordinate_system: components["schemas"]["CoordinateSystem"];
            circuit: components["schemas"]["Circuit"];
            board: components["schemas"]["Board"];
            fab: components["schemas"]["Fab"];
        };
        DiagnosticId: string;
        ObjectRef: string;
        /** @enum {string} */
        PhysicalLayer: "F.Cu" | "In1.Cu" | "In2.Cu" | "B.Cu" | "F.Mask" | "B.Mask" | "F.Paste" | "B.Paste" | "F.SilkS" | "B.SilkS" | "F.Fab" | "B.Fab" | "F.CrtYd" | "B.CrtYd" | "Edge.Cuts" | "User.Drawings" | "User.Comments";
        DiagnosticLocation: {
            x_um: components["schemas"]["CoordinateUm"];
            y_um: components["schemas"]["CoordinateUm"];
            layer: components["schemas"]["PhysicalLayer"] | null;
        };
        Measurement: {
            name: components["schemas"]["StableId"];
            value: number;
            /** @enum {string} */
            unit: "um" | "um2" | "mdeg" | "count";
        };
        Diagnostic: {
            id: components["schemas"]["DiagnosticId"];
            code: string;
            objects: components["schemas"]["ObjectRef"][];
            location: components["schemas"]["DiagnosticLocation"] | null;
            measurements: components["schemas"]["Measurement"][];
            message: string;
        };
        ErrorBody: {
            code: string;
            message: string;
            path: string | null;
            current_revision: components["schemas"]["Revision"] | null;
            diagnostics: components["schemas"]["Diagnostic"][];
        };
        RawAngleMdeg: number;
        Operation: {
            /** @constant */
            type: "set_project_name";
            name: components["schemas"]["Name"];
        } | {
            /** @constant */
            type: "add_part";
            part: components["schemas"]["CircuitPart"];
        } | {
            /** @constant */
            type: "update_part";
            part_id: components["schemas"]["StableId"];
            reference: components["schemas"]["Reference"];
            value: string;
        } | {
            /** @constant */
            type: "remove_part";
            part_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "migrate_part_asset";
            part_id: components["schemas"]["StableId"];
            part_type: components["schemas"]["AssetRef"];
            package_variant_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "add_net";
            net: components["schemas"]["Net"];
        } | {
            /** @constant */
            type: "update_net";
            net: components["schemas"]["Net"];
        } | {
            /** @constant */
            type: "remove_net";
            net_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "set_no_connect";
            pin: components["schemas"]["PinRef"];
            present: boolean;
        } | {
            /** @constant */
            type: "add_net_class";
            net_class: components["schemas"]["NetClass"];
        } | {
            /** @constant */
            type: "update_net_class";
            net_class: components["schemas"]["NetClass"];
        } | {
            /** @constant */
            type: "remove_net_class";
            net_class_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "set_outline";
            outline: components["schemas"]["BoardOutline"];
        } | {
            /** @constant */
            type: "set_stackup";
            stackup: components["schemas"]["Stackup"];
        } | {
            /** @constant */
            type: "set_rules";
            rules: components["schemas"]["RuleSet"];
        } | {
            /** @constant */
            type: "place_part";
            part_id: components["schemas"]["StableId"];
            position: components["schemas"]["PointUm"];
            rotation_mdeg: components["schemas"]["RawAngleMdeg"];
            /** @enum {string} */
            side: "F" | "B";
        } | {
            /** @constant */
            type: "move_part";
            part_id: components["schemas"]["StableId"];
            position: components["schemas"]["PointUm"];
        } | {
            /** @constant */
            type: "rotate_part";
            part_id: components["schemas"]["StableId"];
            rotation_mdeg: components["schemas"]["RawAngleMdeg"];
        } | {
            /** @constant */
            type: "flip_part";
            part_id: components["schemas"]["StableId"];
            /** @enum {string} */
            side: "F" | "B";
        } | {
            /** @constant */
            type: "unplace_part";
            part_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "set_fab_part";
            fab_part: components["schemas"]["FabPart"];
        } | {
            /** @constant */
            type: "set_fab_profile";
            /** @constant */
            profile: "jlcpcb";
        } | {
            /** @constant */
            type: "add_trace";
            trace: components["schemas"]["Trace"];
        } | {
            /** @constant */
            type: "update_trace";
            trace: components["schemas"]["Trace"];
        } | {
            /** @constant */
            type: "remove_trace";
            trace_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "add_via";
            via: components["schemas"]["Via"];
        } | {
            /** @constant */
            type: "update_via";
            via: components["schemas"]["Via"];
        } | {
            /** @constant */
            type: "remove_via";
            via_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "add_zone_intent";
            zone_intent: components["schemas"]["ZoneIntent"];
        } | {
            /** @constant */
            type: "update_zone_intent";
            zone_intent: components["schemas"]["ZoneIntent"];
        } | {
            /** @constant */
            type: "remove_zone_intent";
            zone_intent_id: components["schemas"]["StableId"];
        } | {
            /** @constant */
            type: "add_region";
            region: components["schemas"]["ConductiveRegion"];
        } | {
            /** @constant */
            type: "update_region";
            region: components["schemas"]["ConductiveRegion"];
        } | {
            /** @constant */
            type: "remove_region";
            region_id: components["schemas"]["StableId"];
        };
        OperationEnvelope: {
            op_id: components["schemas"]["StableId"];
            author: string;
            expected_revision: components["schemas"]["Revision"];
            strict_drc: boolean;
            operations: components["schemas"]["Operation"][];
        };
        OperationItemResult: {
            index: number;
            type: string;
            object_ids: components["schemas"]["ObjectRef"][];
        };
        DiagnosticDelta: {
            added: components["schemas"]["Diagnostic"][];
            removed: components["schemas"]["DiagnosticId"][];
        };
        OperationResult: {
            project_id: components["schemas"]["StableId"];
            op_id: components["schemas"]["StableId"];
            previous_revision: components["schemas"]["Revision"];
            revision: components["schemas"]["Revision"];
            persisted: boolean;
            replayed: boolean;
            results: components["schemas"]["OperationItemResult"][];
            diagnostic_delta: components["schemas"]["DiagnosticDelta"];
        };
        HistoryResponse: {
            project_id: components["schemas"]["StableId"];
            envelopes: components["schemas"]["OperationEnvelope"][];
        };
        Pin: {
            number: components["schemas"]["PinNumber"];
            name: string;
            /** @enum {string} */
            type: "passive" | "input" | "output" | "bidirectional" | "tri_state" | "power_in" | "power_out" | "open_collector" | "open_emitter" | "unspecified";
        };
        SymbolUnit: {
            id: components["schemas"]["StableId"];
            name: components["schemas"]["Name"] | null;
            pin_numbers: components["schemas"]["PinNumber"][];
        };
        PadNumber: string;
        PinPadMap: {
            pin_number: components["schemas"]["PinNumber"];
            pad_numbers: components["schemas"]["PadNumber"][];
        };
        PackageBinding: {
            id: components["schemas"]["StableId"];
            name: components["schemas"]["Name"] | null;
            footprint: components["schemas"]["AssetRef"];
            pin_pad_map: components["schemas"]["PinPadMap"][];
        };
        PartType: {
            id: components["schemas"]["StableId"];
            version: components["schemas"]["AssetVersion"];
            digest: components["schemas"]["Digest"];
            name: components["schemas"]["Name"];
            manufacturer: string | null;
            pins: components["schemas"]["Pin"][];
            symbol_units: components["schemas"]["SymbolUnit"][];
            package_variants: components["schemas"]["PackageBinding"][];
        };
        SizeUm: {
            w_um: components["schemas"]["PositiveLengthUm"];
            h_um: components["schemas"]["PositiveLengthUm"];
        };
        PadShape: {
            /** @constant */
            kind: "circle";
            diameter_um: components["schemas"]["PositiveLengthUm"];
        } | {
            /** @constant */
            kind: "rect";
            size: components["schemas"]["SizeUm"];
        } | {
            /** @constant */
            kind: "roundrect";
            size: components["schemas"]["SizeUm"];
            radius_um: components["schemas"]["PositiveLengthUm"];
        } | {
            /** @constant */
            kind: "oval";
            size: components["schemas"]["SizeUm"];
        } | {
            /** @constant */
            kind: "polygon";
            rings: components["schemas"]["RingUm"][];
        };
        /** @enum {string} */
        FootprintCopperLayer: "*.Cu" | "F.Cu" | "B.Cu";
        PadCopper: {
            /** @constant */
            mode: "surface";
            layer: components["schemas"]["FootprintCopperLayer"];
        } | {
            /** @constant */
            mode: "span";
            /** @constant */
            from_layer: "F.Cu";
            /** @constant */
            to_layer: "B.Cu";
        };
        /** @enum {string} */
        FootprintMaskLayer: "*.Mask" | "F.Mask" | "B.Mask";
        /** @enum {string} */
        FootprintPasteLayer: "*.Paste" | "F.Paste" | "B.Paste";
        /** @enum {string} */
        FootprintLayerSelector: "*.Cu" | "F.Cu" | "B.Cu" | "*.Mask" | "F.Mask" | "B.Mask" | "*.Paste" | "F.Paste" | "B.Paste";
        LayerShapeOverride: {
            layer: components["schemas"]["FootprintLayerSelector"];
            shape: components["schemas"]["PadShape"];
        };
        Drill: {
            /** @constant */
            kind: "round";
            diameter_um: components["schemas"]["PositiveLengthUm"];
            offset: components["schemas"]["PointUm"];
        } | {
            /** @constant */
            kind: "slot";
            length_um: components["schemas"]["PositiveLengthUm"];
            width_um: components["schemas"]["PositiveLengthUm"];
            rotation_mdeg: components["schemas"]["NormalizedAngleMdeg"];
            offset: components["schemas"]["PointUm"];
        };
        ThermalOverride: {
            spoke_count: number;
            spoke_width_um: components["schemas"]["PositiveLengthUm"];
            gap_um: components["schemas"]["NonNegativeLengthUm"];
            angle_offset_mdeg: components["schemas"]["NormalizedAngleMdeg"];
        };
        Pad: {
            number: components["schemas"]["PadNumber"];
            /** @enum {string} */
            kind: "smd" | "pth" | "npth";
            at: components["schemas"]["PointUm"];
            rotation_mdeg: components["schemas"]["NormalizedAngleMdeg"];
            shape: components["schemas"]["PadShape"];
            copper: components["schemas"]["PadCopper"] | null;
            mask_layers: components["schemas"]["FootprintMaskLayer"][];
            paste_layers: components["schemas"]["FootprintPasteLayer"][];
            mask_expansion_um: components["schemas"]["ExpansionUm"];
            paste_expansion_um: components["schemas"]["ExpansionUm"];
            layer_shape_overrides: components["schemas"]["LayerShapeOverride"][];
            drill: components["schemas"]["Drill"] | null;
            /** @enum {string} */
            zone_connect: "inherit" | "solid" | "thermal" | "none";
            thermal: components["schemas"]["ThermalOverride"] | null;
        };
        /** @enum {string} */
        HorizontalJustify: "left" | "center" | "right";
        /** @enum {string} */
        VerticalJustify: "bottom" | "middle" | "top";
        Graphic: {
            id: components["schemas"]["StableId"];
            /** @constant */
            kind: "line";
            layer: components["schemas"]["PhysicalLayer"];
            from: components["schemas"]["PointUm"];
            to: components["schemas"]["PointUm"];
            width_um: components["schemas"]["PositiveLengthUm"];
        } | {
            id: components["schemas"]["StableId"];
            /** @constant */
            kind: "arc";
            layer: components["schemas"]["PhysicalLayer"];
            from: components["schemas"]["PointUm"];
            to: components["schemas"]["PointUm"];
            center: components["schemas"]["PointUm"];
            direction: components["schemas"]["ArcDirection"];
            width_um: components["schemas"]["PositiveLengthUm"];
        } | {
            id: components["schemas"]["StableId"];
            /** @constant */
            kind: "polygon";
            layer: components["schemas"]["PhysicalLayer"];
            rings: components["schemas"]["RingUm"][];
            filled: boolean;
            width_um: number | null;
        } | {
            id: components["schemas"]["StableId"];
            /** @constant */
            kind: "rect";
            layer: components["schemas"]["PhysicalLayer"];
            center: components["schemas"]["PointUm"];
            size: components["schemas"]["SizeUm"];
            rotation_mdeg: components["schemas"]["NormalizedAngleMdeg"];
            filled: boolean;
            width_um: number | null;
        } | {
            id: components["schemas"]["StableId"];
            /** @constant */
            kind: "circle";
            layer: components["schemas"]["PhysicalLayer"];
            center: components["schemas"]["PointUm"];
            radius_um: components["schemas"]["PositiveLengthUm"];
            filled: boolean;
            width_um: number | null;
        } | {
            id: components["schemas"]["StableId"];
            /** @constant */
            kind: "text";
            layer: components["schemas"]["PhysicalLayer"];
            at: components["schemas"]["PointUm"];
            text: string;
            font_size: components["schemas"]["SizeUm"];
            stroke_width_um: components["schemas"]["PositiveLengthUm"];
            rotation_mdeg: components["schemas"]["NormalizedAngleMdeg"];
            mirrored: boolean;
            horizontal_justify: components["schemas"]["HorizontalJustify"];
            vertical_justify: components["schemas"]["VerticalJustify"];
        };
        Footprint: {
            id: components["schemas"]["StableId"];
            version: components["schemas"]["AssetVersion"];
            digest: components["schemas"]["Digest"];
            name: components["schemas"]["Name"];
            origin: components["schemas"]["PointUm"];
            pads: components["schemas"]["Pad"][];
            graphics: components["schemas"]["Graphic"][];
            courtyard: components["schemas"]["PolygonUm"] | null;
        };
        PartsResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            parts: components["schemas"]["CircuitPart"][];
        };
        NetsResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            nets: components["schemas"]["Net"][];
            net_classes: components["schemas"]["NetClass"][];
        };
        ConductiveComponent: {
            id: components["schemas"]["StableId"];
            objects: components["schemas"]["ObjectRef"][];
            pins: components["schemas"]["PinRef"][];
            pads: components["schemas"]["ObjectRef"][];
        };
        ShortRecord: {
            component_id: components["schemas"]["StableId"];
            net_ids: components["schemas"]["StableId"][];
            objects: components["schemas"]["ObjectRef"][];
            locations: components["schemas"]["PointUm"][];
        };
        ConnectivityResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            net_id: components["schemas"]["StableId"];
            complete: boolean;
            components: components["schemas"]["ConductiveComponent"][];
            remaining_endpoints: components["schemas"]["PinRef"][];
            shorts: components["schemas"]["ShortRecord"][];
        };
        BoardResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            board: components["schemas"]["Board"];
        };
        CopperResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            copper: components["schemas"]["Copper"];
        };
        Airwire: {
            net_id: components["schemas"]["StableId"];
            from: components["schemas"]["PointUm"];
            to: components["schemas"]["PointUm"];
            length_um: components["schemas"]["NonNegativeLengthUm"];
        };
        RatsnestResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            airwires: components["schemas"]["Airwire"][];
        };
        CheckSection: {
            /** @enum {string} */
            status: "pass" | "warn" | "fail";
            errors: components["schemas"]["Diagnostic"][];
            warnings: components["schemas"]["Diagnostic"][];
        };
        RouteSection: {
            /** @enum {string} */
            status: "complete" | "incomplete" | "fail";
            errors: components["schemas"]["Diagnostic"][];
            warnings: components["schemas"]["Diagnostic"][];
            unrouted_nets: components["schemas"]["StableId"][];
            disconnected_components: {
                [key: string]: number;
            };
            airwires: number;
            via_count: number;
            total_trace_um: components["schemas"]["NonNegativeLengthUm"];
        };
        FabSection: {
            /** @enum {string} */
            status: "pass" | "warn" | "fail";
            errors: components["schemas"]["Diagnostic"][];
            warnings: components["schemas"]["Diagnostic"][];
            missing_lcsc: components["schemas"]["Reference"][];
            dnp_parts: components["schemas"]["Reference"][];
        };
        ChecksEnvelope: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            erc: components["schemas"]["CheckSection"];
            placement: components["schemas"]["CheckSection"];
            drc: components["schemas"]["CheckSection"];
            route: components["schemas"]["RouteSection"];
            fab: components["schemas"]["FabSection"];
        };
        BoundsUm: {
            min_x_um: components["schemas"]["CoordinateUm"];
            min_y_um: components["schemas"]["CoordinateUm"];
            max_x_um: components["schemas"]["CoordinateUm"];
            max_y_um: components["schemas"]["CoordinateUm"];
        };
        /** @enum {string} */
        SpatialKind: "pad" | "drill" | "trace" | "via" | "region" | "zone_intent" | "outline" | "placement" | "courtyard" | "graphic";
        SpatialQuery: {
            bbox: components["schemas"]["BoundsUm"];
            layers: components["schemas"]["PhysicalLayer"][];
            kinds: components["schemas"]["SpatialKind"][];
            include_geometry: boolean;
        };
        SpatialObject: {
            object_ref: components["schemas"]["ObjectRef"];
            kind: components["schemas"]["SpatialKind"];
            bounds: components["schemas"]["BoundsUm"];
            layers: components["schemas"]["PhysicalLayer"][];
            net_id: components["schemas"]["StableId"] | null;
            geometry: Record<string, never> | null;
        };
        SpatialResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            query: components["schemas"]["SpatialQuery"];
            objects: components["schemas"]["SpatialObject"][];
        };
        NearestObstacle: {
            object_ref: components["schemas"]["ObjectRef"];
            layer: components["schemas"]["PhysicalLayer"];
            probe_point: components["schemas"]["PointUm"];
            obstacle_point: components["schemas"]["PointUm"];
            actual_clearance_um: components["schemas"]["NonNegativeLengthUm"];
            overlap: boolean;
        };
        Collision: {
            object_ref: components["schemas"]["ObjectRef"];
            layer: components["schemas"]["PhysicalLayer"];
            point: components["schemas"]["PointUm"];
        };
        ClearanceResponse: {
            project_id: components["schemas"]["StableId"];
            revision: components["schemas"]["Revision"];
            legal: boolean;
            required_clearance_um: components["schemas"]["NonNegativeLengthUm"];
            actual_clearance_um: number | null;
            nearest: components["schemas"]["NearestObstacle"] | null;
            collisions: components["schemas"]["Collision"][];
        };
        CandidateCopper: components["schemas"]["Trace"] | components["schemas"]["Via"] | components["schemas"]["ConductiveRegion"];
        CandidateCheckRequest: {
            candidates: components["schemas"]["CandidateCopper"][];
            ignore_objects: components["schemas"]["ObjectRef"][];
            strict_rules: boolean;
        };
        ConnectivityDelta: {
            joined: components["schemas"]["StableId"][][];
            split: components["schemas"]["StableId"][][];
        };
        CandidateCheckResponse: {
            legal: boolean;
            collisions: components["schemas"]["Collision"][];
            diagnostics: components["schemas"]["Diagnostic"][];
            connectivity_delta: components["schemas"]["ConnectivityDelta"];
        };
        LeaseState: {
            author: string;
            acquired_at: number;
            expires_at: number | null;
        };
        LeaseRequest: {
            author: string;
        };
    };
    responses: never;
    parameters: never;
    requestBodies: never;
    headers: never;
    pathItems: never;
}
export type $defs = Record<string, never>;
export interface operations {
    createProject: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateProjectRequest"];
            };
        };
        responses: {
            /** @description Created */
            201: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ProjectSnapshot"];
                };
            };
            /** @description Schema or semantic validation failure. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProject: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    /** @description Quoted revision tag, e.g. "rev-3". */
                    ETag: string;
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ProjectSnapshot"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    commitOperations: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["OperationEnvelope"];
            };
        };
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["OperationResult"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Revision or operation-id conflict. */
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Schema or semantic validation failure (including strict DRC rejection). */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    validateOperations: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["OperationEnvelope"];
            };
        };
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["OperationResult"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Revision or operation-id conflict. */
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Schema or semantic validation failure (including strict DRC rejection). */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProjectHistory: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["HistoryResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    createPartType: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["PartType"];
            };
        };
        responses: {
            /** @description Created */
            201: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["PartType"];
                };
            };
            /** @description Asset-version conflict. */
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Schema or semantic validation failure. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getPartTypeVersion: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Part-type stable identifier. */
                id: string;
                /** @description Immutable asset version (positive integer). */
                version: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["PartType"];
                };
            };
            /** @description Asset not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    createFootprint: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["Footprint"];
            };
        };
        responses: {
            /** @description Created */
            201: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Footprint"];
                };
            };
            /** @description Asset-version conflict. */
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Schema or semantic validation failure. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getFootprintVersion: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Footprint stable identifier. */
                id: string;
                /** @description Immutable asset version (positive integer). */
                version: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Footprint"];
                };
            };
            /** @description Asset not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProjectParts: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["PartsResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProjectNets: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["NetsResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getNetConnectivity: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
                /** @description Net stable identifier. */
                netId: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ConnectivityResponse"];
                };
            };
            /** @description Project or net not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProjectBoard: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["BoardResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProjectCopper: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["CopperResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProjectRatsnest: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["RatsnestResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getProjectChecks: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ChecksEnvelope"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getSpatial: {
        parameters: {
            query: {
                /**
                 * @description Comma-separated bounding box "min_x_um,min_y_um,max_x_um,max_y_um" (integer micrometres).
                 * @example 0,0,20000,12000
                 */
                bbox: string;
                /**
                 * @description Comma-separated physical layer names (e.g. "F.Cu,B.Cu").
                 * @example F.Cu,B.Cu
                 */
                layers: string;
                /**
                 * @description Optional comma-separated spatial kinds; empty means all kinds. Allowed: pad, drill, trace, via, region, zone_intent, outline, placement, courtyard, graphic.
                 * @example pad,trace,via
                 */
                kinds?: string;
                /** @description When true, include per-object geometry; otherwise geometry is null. Defaults to false. */
                include_geometry?: boolean;
            };
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SpatialResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Malformed or missing query parameters. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getClearance: {
        parameters: {
            query: {
                /**
                 * @description Comma-separated probe point "x_um,y_um". Exactly one of `point` or `path` is required.
                 * @example 10000,5000
                 */
                point?: string;
                /**
                 * @description Comma-separated polyline "x1,y1,x2,y2,..." (at least two points). Requires `width_um`. Exactly one of `point` or `path` is required.
                 * @example 5000,7000,15000,7000
                 */
                path?: string;
                /**
                 * @description Probe path width in micrometres; required when `path` is used.
                 * @example 200
                 */
                width_um?: number;
                /**
                 * @description Optional comma-separated physical layer names.
                 * @example F.Cu
                 */
                layers?: string;
                /**
                 * @description Required clearance in micrometres (non-negative).
                 * @example 200
                 */
                required_clearance_um: number;
                /**
                 * @description Optional net whose own copper is excluded from obstacles.
                 * @example net_signal
                 */
                net_id?: string;
                /** @description Optional comma-separated object references to ignore. */
                ignore_objects?: string;
            };
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ClearanceResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Malformed or missing query parameters. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    checkCandidates: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CandidateCheckRequest"];
            };
        };
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["CandidateCheckResponse"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Schema or semantic validation failure. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getWiringSvg: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "image/svg+xml": string;
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getBoardSvg: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "image/svg+xml": string;
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getGerberZip: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    /** @description Attachment filename, e.g. attachment; filename="<project>-r<rev>-gerber.zip". */
                    "Content-Disposition": string;
                    [name: string]: unknown;
                };
                content: {
                    "application/zip": string;
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Project is not manufacturable. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getBomCsv: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    /** @description Attachment filename, e.g. attachment; filename="<project>-r<rev>-bom.csv". */
                    "Content-Disposition": string;
                    [name: string]: unknown;
                };
                content: {
                    "text/csv": string;
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Project is not manufacturable. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getCplCsv: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OK */
            200: {
                headers: {
                    /** @description Attachment filename, e.g. attachment; filename="<project>-r<rev>-cpl.csv". */
                    "Content-Disposition": string;
                    [name: string]: unknown;
                };
                content: {
                    "text/csv": string;
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Project is not manufacturable. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    getLease: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Active lease. */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["LeaseState"];
                };
            };
            /** @description No active lease. */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
        };
    };
    acquireLease: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["LeaseRequest"];
            };
        };
        responses: {
            /** @description OK */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["LeaseState"];
                };
            };
            /** @description Project not found. */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Active lease is held by a different author. */
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
            /** @description Schema validation failure. */
            422: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
    releaseLease: {
        parameters: {
            query?: {
                /** @description The lease author label to release. An empty or omitted value releases an unlabelled lease. */
                author?: string;
            };
            header?: never;
            path: {
                /** @description Project stable identifier. */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description No content */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Active lease is held by a different author. */
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorEnvelope"];
                };
            };
        };
    };
}

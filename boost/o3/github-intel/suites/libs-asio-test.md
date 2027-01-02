# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.572393 | 3.498140 | 2.936038 | 0.001913 | 0.001880 | 0.001894 |
| any_completion_executor_select.test | RUN | 0.586140 | 3.546978 | 3.107965 | 0.001951 | 0.001817 | 0.001982 |
| any_completion_handler.test | RUN | 0.610156 | 3.154159 | 2.715150 | 0.001262 | 0.001482 | 0.001412 |
| any_completion_handler_select.test | RUN | 0.615911 | 3.271107 | 2.926210 | 0.001532 | 0.001563 | 0.001394 |
| any_io_executor.test | RUN | 0.608200 | 3.795700 | 3.284306 | 0.001708 | 0.001833 | 0.002059 |
| any_io_executor_select.test | RUN | 0.614081 | 3.759287 | 3.347823 | 0.001549 | 0.002122 | 0.001725 |
| append.test | RUN | 0.523348 | 3.018372 | 2.428012 | 0.001237 | 0.001401 | 0.001333 |
| append_select.test | RUN | 0.526479 | 3.051578 | 2.451019 | 0.001289 | 0.001377 | 0.001419 |
| as_tuple.test | RUN | 0.673982 | 3.640178 | 3.418947 | 0.001244 | 0.001416 | 0.001299 |
| as_tuple_select.test | RUN | 0.686586 | 3.609107 | 3.409929 | 0.001299 | 0.001444 | 0.001224 |
| associated_allocator.test | LINK | 0.130760 | 0.299330 | 0.365928 | — | — | — |
| associated_allocator_select.test | LINK | 0.132697 | 0.288854 | 0.363043 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.143800 | 0.316827 | 0.386094 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.144656 | 0.312532 | 0.389537 | — | — | — |
| associated_executor.test | LINK | 0.211587 | 0.555697 | 0.632182 | — | — | — |
| associated_executor_select.test | LINK | 0.207417 | 0.559915 | 0.641231 | — | — | — |
| associated_immediate_executor.test | LINK | 0.192285 | 0.513543 | 0.580241 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.195667 | 0.507519 | 0.575720 | — | — | — |
| associator.test | LINK | 0.102903 | 0.247479 | 0.300335 | — | — | — |
| associator_select.test | LINK | 0.103300 | 0.246237 | 0.303666 | — | — | — |
| awaitable.test | LINK | 0.098855 | 0.244657 | 0.300512 | — | — | — |
| awaitable_select.test | LINK | 0.104593 | 0.249291 | 0.295049 | — | — | — |
| basic_datagram_socket.test | LINK | 0.326342 | 0.776683 | 1.122935 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.336012 | 0.808539 | 1.144932 | — | — | — |
| basic_deadline_timer.test | LINK | 0.391294 | 0.922149 | 1.274626 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.398879 | 0.938281 | 1.299045 | — | — | — |
| basic_file.test | LINK | 0.106721 | 0.243973 | 0.289254 | — | — | — |
| basic_file_select.test | LINK | 0.105462 | 0.244918 | 0.294678 | — | — | — |
| basic_random_access_file.test | LINK | 0.103862 | 0.237000 | 0.301167 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.107502 | 0.246152 | 0.290019 | — | — | — |
| basic_raw_socket.test | LINK | 0.329550 | 0.788054 | 1.120010 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.335642 | 0.797975 | 1.161275 | — | — | — |
| basic_readable_pipe.test | LINK | 0.319764 | 0.741758 | 0.977007 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.337729 | 0.801634 | 1.175255 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.331351 | 0.784788 | 1.121454 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.334858 | 0.794606 | 1.146561 | — | — | — |
| basic_signal_set.test | LINK | 0.304439 | 0.725126 | 0.875388 | — | — | — |
| basic_signal_set_select.test | LINK | 0.325968 | 0.774698 | 1.082378 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.335433 | 0.790473 | 1.129664 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.339273 | 0.808916 | 1.144414 | — | — | — |
| basic_stream_file.test | LINK | 0.104394 | 0.248201 | 0.301876 | — | — | — |
| basic_stream_file_select.test | LINK | 0.105211 | 0.251862 | 0.296735 | — | — | — |
| basic_stream_socket.test | LINK | 0.326080 | 0.795465 | 1.119230 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.332981 | 0.804071 | 1.145597 | — | — | — |
| basic_streambuf.test | LINK | 0.157989 | 0.360751 | 0.430331 | — | — | — |
| basic_streambuf_select.test | LINK | 0.160872 | 0.356550 | 0.427611 | — | — | — |
| basic_waitable_timer.test | LINK | 0.310817 | 0.730603 | 1.063474 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.316793 | 0.753786 | 1.073465 | — | — | — |
| basic_writable_pipe.test | LINK | 0.317844 | 0.742471 | 0.984772 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.332046 | 0.800785 | 1.176560 | — | — | — |
| bind_allocator.test | RUN | 0.563025 | 3.016321 | 2.637463 | 0.001768 | 0.001888 | 0.001606 |
| bind_allocator_select.test | RUN | 0.571711 | 3.100118 | 2.612487 | 0.001253 | 0.001650 | 0.001174 |
| bind_cancellation_slot.test | RUN | 0.575875 | 3.108335 | 2.717693 | 0.001094 | 0.001002 | 0.000974 |
| bind_cancellation_slot_select.test | RUN | 0.567672 | 3.081695 | 2.588199 | 0.000989 | 0.001036 | 0.001003 |
| bind_executor.test | RUN | 0.388418 | 2.099718 | 1.685186 | 0.001623 | 0.001632 | 0.001657 |
| bind_executor_select.test | RUN | 0.390349 | 2.111659 | 1.678711 | 0.001454 | 0.001466 | 0.001444 |
| bind_immediate_executor.test | RUN | 0.287734 | 1.712572 | 1.063666 | 0.000975 | 0.000974 | 0.000942 |
| bind_immediate_executor_select.test | RUN | 0.295967 | 1.674789 | 1.165089 | 0.000917 | 0.001011 | 0.000945 |
| buffer.test | RUN | 0.185500 | 0.710525 | 0.623777 | 0.000952 | 0.000929 | 0.000893 |
| buffer_select.test | RUN | 0.184966 | 0.702891 | 0.619010 | 0.000900 | 0.000909 | 0.000857 |
| buffer_registration.test | LINK | 0.130432 | 0.346268 | 0.361410 | — | — | — |
| buffer_registration_select.test | LINK | 0.130526 | 0.347131 | 0.362679 | — | — | — |
| buffered_read_stream.test | RUN | 0.660633 | 4.601703 | 3.688174 | 0.001250 | 0.001764 | 0.001786 |
| buffered_read_stream_select.test | RUN | 0.663861 | 4.795071 | 3.786698 | 0.001240 | 0.001894 | 0.001768 |
| buffered_stream.test | RUN | 0.900744 | 7.352331 | 6.763068 | 0.001553 | 0.001728 | 0.001703 |
| buffered_stream_select.test | RUN | 0.990165 | 7.447929 | 6.616585 | 0.001772 | 0.001870 | 0.001711 |
| buffered_write_stream.test | RUN | 1.145231 | 6.346270 | 5.849275 | 0.001765 | 0.001705 | 0.001731 |
| buffered_write_stream_select.test | RUN | 1.168495 | 6.480490 | 5.629831 | 0.001536 | 0.001673 | 0.001638 |
| buffers_iterator.test | RUN | 0.247305 | 0.549806 | 0.895992 | 0.001188 | 0.001288 | 0.001173 |
| buffers_iterator_select.test | RUN | 0.245728 | 0.558962 | 0.895395 | 0.001220 | 0.001289 | 0.001328 |
| cancel_after.test | RUN | 0.900962 | 4.991004 | 4.179083 | 0.003322 | 0.003748 | 0.003486 |
| cancel_after_select.test | RUN | 0.904245 | 4.978948 | 4.116781 | 0.003340 | 0.003737 | 0.003537 |
| cancel_at.test | RUN | 0.779678 | 4.484273 | 4.102632 | 0.003099 | 0.003158 | 0.003153 |
| cancel_at_select.test | RUN | 0.726165 | 4.373990 | 4.078287 | 0.002882 | 0.003120 | 0.003178 |
| cancellation_signal.test | LINK | 0.092851 | 0.203899 | 0.253498 | — | — | — |
| cancellation_signal_select.test | LINK | 0.094293 | 0.203517 | 0.326095 | — | — | — |
| cancellation_state.test | LINK | 0.094361 | 0.202819 | 0.375082 | — | — | — |
| cancellation_state_select.test | LINK | 0.110368 | 0.202987 | 0.375971 | — | — | — |
| cancellation_type.test | LINK | 0.090283 | 0.159252 | 0.301374 | — | — | — |
| cancellation_type_select.test | LINK | 0.109679 | 0.161500 | 0.293194 | — | — | — |
| co_composed.test | RUN | 0.106432 | 0.162269 | 0.292274 | 0.001450 | 0.000982 | 0.001154 |
| co_composed_select.test | RUN | 0.109629 | 0.170807 | 0.294567 | 0.001220 | 0.000898 | 0.001129 |
| co_spawn.test | LINK | 0.106516 | 0.244653 | 0.298449 | — | — | — |
| co_spawn_select.test | LINK | 0.107784 | 0.237900 | 0.292351 | — | — | — |
| completion_condition.test | LINK | 0.139726 | 0.372793 | 0.398417 | — | — | — |
| completion_condition_select.test | LINK | 0.141749 | 0.370355 | 0.395178 | — | — | — |
| compose.test | RUN | 0.714142 | 3.839612 | 3.407781 | 0.001760 | 0.001957 | 0.002076 |
| compose_select.test | RUN | 0.713317 | 3.804221 | 3.380157 | 0.001898 | 0.002093 | 0.001727 |
| composed.test | RUN | 0.701919 | 3.760267 | 3.296670 | 0.001315 | 0.001658 | 0.001504 |
| composed_select.test | RUN | 0.695618 | 3.712885 | 3.282975 | 0.001330 | 0.001392 | 0.001402 |
| config.test | RUN | 0.369638 | 2.371479 | 1.432249 | 0.001430 | 0.001501 | 0.001214 |
| config_select.test | RUN | 0.399347 | 2.492202 | 1.674418 | 0.001587 | 0.001297 | 0.001273 |
| connect.test | LINK | 1.282406 | 8.090897 | 6.944853 | — | — | — |
| connect_select.test | LINK | 1.298726 | 8.133575 | 6.982650 | — | — | — |
| connect_pipe.test | RUN | 0.596877 | 3.078839 | 2.632998 | 0.001500 | 0.001657 | 0.001370 |
| connect_pipe_select.test | RUN | 0.612402 | 3.208443 | 2.809672 | 0.001437 | 0.001715 | 0.001277 |
| consign.test | RUN | 0.521866 | 2.984401 | 2.443138 | 0.001468 | 0.001380 | 0.001431 |
| consign_select.test | RUN | 0.528286 | 3.029956 | 2.451360 | 0.001403 | 0.001446 | 0.001199 |
| coroutine.test | LINK | 0.114474 | 0.289500 | 0.338139 | — | — | — |
| coroutine_select.test | LINK | 0.114843 | 0.290078 | 0.332027 | — | — | — |
| deadline_timer.test | RUN | 0.769195 | 3.949939 | 3.399027 | 0.002653 | 0.003012 | 0.003145 |
| deadline_timer_select.test | RUN | 0.779259 | 3.904901 | 3.368505 | 0.002608 | 0.003205 | 0.002270 |
| deferred.test | RUN | 0.119418 | 0.260147 | 0.315590 | 0.001362 | 0.001349 | 0.001248 |
| deferred_select.test | RUN | 0.120638 | 0.272252 | 0.315798 | 0.001222 | 0.001304 | 0.001134 |
| detached.test | LINK | 0.138955 | 0.292644 | 0.353209 | — | — | — |
| detached_select.test | LINK | 0.138021 | 0.293533 | 0.352624 | — | — | — |
| disposition.test | RUN | 0.162931 | 0.716473 | 0.666943 | 0.000984 | 0.001521 | 0.001316 |
| disposition_select.test | RUN | 0.128093 | 0.710837 | 0.666284 | 0.000985 | 0.001359 | 0.001325 |
| error.test | RUN | 0.119885 | 0.680405 | 0.588529 | 0.000942 | 0.001421 | 0.001301 |
| error_select.test | RUN | 0.117930 | 0.682971 | 0.587686 | 0.000914 | 0.001427 | 0.001384 |
| file_base.test | LINK | 0.144607 | 0.560004 | 0.648167 | — | — | — |
| file_base_select.test | LINK | 0.143404 | 0.568464 | 0.573474 | — | — | — |
| fwd_first.test | LINK | 0.337370 | 0.979260 | 1.148614 | — | — | — |
| fwd_last.test | LINK | 0.337820 | 0.886300 | 1.155827 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.125112 | 0.324802 | 0.413477 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.124268 | 0.323947 | 0.414835 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.579160 | 3.053478 | 2.429700 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.561490 | 3.126989 | 2.410536 | — | — | — |
| generic_raw_protocol.test | LINK | 0.568637 | 3.033465 | 2.442576 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.556742 | 3.123019 | 2.424463 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.486552 | 2.575146 | 2.080830 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.480507 | 2.600784 | 2.055550 | — | — | — |
| generic_stream_protocol.test | LINK | 0.514683 | 2.748587 | 2.236019 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.514225 | 2.832873 | 2.211833 | — | — | — |
| high_resolution_timer.test | LINK | 0.210013 | 0.479980 | 0.650820 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.216224 | 0.494731 | 0.665779 | — | — | — |
| immediate.test | LINK | 0.143678 | 0.371415 | 0.398546 | — | — | — |
| immediate_select.test | LINK | 0.141220 | 0.368419 | 0.397705 | — | — | — |
| inline_executor.test | RUN | 0.178813 | 0.577888 | 0.601598 | 0.000973 | 0.000980 | 0.000927 |
| inline_executor_select.test | RUN | 0.180532 | 0.581722 | 0.599869 | 0.000919 | 0.000953 | 0.001233 |
| inline_or_executor.test | RUN | 0.304545 | 1.765596 | 1.213658 | 0.000989 | 0.000988 | 0.000926 |
| inline_or_executor_select.test | RUN | 0.314263 | 1.809125 | 1.304833 | 0.000955 | 0.000938 | 0.000947 |
| io_context.test | RUN | 0.449487 | 2.721155 | 2.120991 | 0.001990 | 0.001994 | 0.002049 |
| io_context_select.test | RUN | 0.456664 | 2.664648 | 2.106473 | 0.001631 | 0.001864 | 0.001792 |
| io_context_strand.test | RUN | 0.421182 | 2.293067 | 1.859492 | 0.001853 | 0.001710 | 0.001678 |
| io_context_strand_select.test | RUN | 0.426540 | 2.258494 | 1.850611 | 0.001661 | 0.001711 | 0.001676 |
| ip_address.test | LINK | 0.149754 | 0.526743 | 0.513063 | — | — | — |
| ip_address_select.test | LINK | 0.148505 | 0.519990 | 0.514325 | — | — | — |
| ip_address_v4.test | LINK | 0.153011 | 0.553520 | 0.911654 | — | — | — |
| ip_address_v4_select.test | LINK | 0.153067 | 0.550791 | 0.918823 | — | — | — |
| ip_address_v6.test | LINK | 0.188898 | 0.725068 | 1.097431 | — | — | — |
| ip_address_v6_select.test | LINK | 0.189400 | 0.719827 | 1.112201 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.128919 | 0.344536 | 0.708928 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.128692 | 0.342118 | 0.711660 | — | — | — |
| ip_basic_resolver.test | LINK | 0.213366 | 0.493874 | 1.068293 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.217496 | 0.511747 | 1.105686 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.069380 | 0.185609 | 0.302287 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.068520 | 0.215674 | 0.297208 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.127212 | 0.487901 | 0.690579 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.127118 | 0.508468 | 0.682405 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.118714 | 0.481916 | 0.665259 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.119537 | 0.475361 | 0.668944 | — | — | — |
| ip_host_name.test | RUN | 0.129774 | 0.658977 | 0.756072 | 0.000910 | 0.001286 | 0.001317 |
| ip_host_name_select.test | RUN | 0.128876 | 0.654201 | 0.755669 | 0.000921 | 0.001284 | 0.001064 |
| ip_icmp.test | RUN | 0.699491 | 6.444094 | 5.100823 | 0.000915 | 0.001348 | 0.001164 |
| ip_icmp_select.test | RUN | 0.685858 | 6.618441 | 4.986171 | 0.000922 | 0.001526 | 0.001228 |
| ip_multicast.test | RUN | 0.392854 | 3.197457 | 2.828109 | 0.001058 | 0.001498 | 0.001359 |
| ip_multicast_select.test | RUN | 0.402388 | 3.137149 | 2.798227 | 0.000975 | 0.001369 | 0.001406 |
| ip_resolver_query_base.test | LINK | 0.081887 | 0.267889 | 0.316422 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.082362 | 0.267805 | 0.310187 | — | — | — |
| ip_tcp.test | RUN | 1.045193 | 9.577109 | 7.800002 | 0.001182 | 0.001982 | 0.001703 |
| ip_tcp_select.test | RUN | 1.029454 | 9.907590 | 7.526695 | 0.001312 | 0.002010 | 0.001628 |
| ip_udp.test | RUN | 0.751097 | 6.746298 | 5.303687 | 0.001272 | 0.001452 | 0.001361 |
| ip_udp_select.test | RUN | 0.741047 | 6.881168 | 5.207889 | 0.001076 | 0.001400 | 0.001291 |
| ip_unicast.test | RUN | 0.353781 | 2.919535 | 2.465701 | 0.001022 | 0.001532 | 0.001370 |
| ip_unicast_select.test | RUN | 0.354030 | 2.928422 | 2.431549 | 0.000975 | 0.001533 | 0.001274 |
| ip_v6_only.test | RUN | 0.366132 | 3.020652 | 2.559284 | 0.001041 | 0.001459 | 0.001144 |
| ip_v6_only_select.test | RUN | 0.372562 | 3.091391 | 2.511367 | 0.001010 | 0.001501 | 0.001199 |
| is_read_buffered.test | RUN | 0.244866 | 0.885120 | 1.297036 | 0.000954 | 0.001348 | 0.001182 |
| is_read_buffered_select.test | RUN | 0.247143 | 0.891592 | 1.317358 | 0.001110 | 0.001302 | 0.001009 |
| is_write_buffered.test | RUN | 0.246806 | 0.885989 | 1.288868 | 0.000882 | 0.001404 | 0.001208 |
| is_write_buffered_select.test | RUN | 0.250741 | 0.896568 | 1.323741 | 0.000886 | 0.001331 | 0.001124 |
| local_basic_endpoint.test | LINK | 0.122324 | 0.492058 | 0.673680 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.120913 | 0.483040 | 0.674826 | — | — | — |
| local_connect_pair.test | LINK | 0.337791 | 2.917428 | 2.342893 | — | — | — |
| local_connect_pair_select.test | LINK | 0.342729 | 2.926366 | 2.294722 | — | — | — |
| local_datagram_protocol.test | LINK | 0.463481 | 3.785561 | 3.299618 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.472012 | 3.840789 | 3.251492 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.481664 | 3.747125 | 3.294763 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.476232 | 3.839416 | 3.266008 | — | — | — |
| local_stream_protocol.test | LINK | 0.438870 | 3.562305 | 3.068562 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.447406 | 3.607726 | 3.007830 | — | — | — |
| placeholders.test | LINK | 0.074635 | 0.258952 | 0.327533 | — | — | — |
| placeholders_select.test | LINK | 0.075348 | 0.256509 | 0.322492 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.215199 | 0.734952 | 0.963352 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.223634 | 0.790748 | 1.161127 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.212622 | 0.727369 | 0.968113 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.220630 | 0.778552 | 1.185558 | — | — | — |
| posix_descriptor_base.test | LINK | 0.081799 | 0.278477 | 0.313178 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.082158 | 0.278796 | 0.315292 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.451068 | 3.672662 | 3.133043 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.455893 | 3.725166 | 3.179922 | — | — | — |
| prepend.test | RUN | 0.435924 | 2.957496 | 2.418562 | 0.001252 | 0.001367 | 0.001363 |
| prepend_select.test | RUN | 0.452960 | 3.031513 | 2.406966 | 0.001315 | 0.001341 | 0.001231 |
| random_access_file.test | LINK | 0.296414 | 0.680650 | 0.790089 | — | — | — |
| random_access_file_select.test | LINK | 0.309542 | 0.713722 | 0.995735 | — | — | — |
| read.test | RUN | 2.625499 | 18.855795 | 14.135587 | 0.001782 | 0.001808 | 0.001904 |
| read_select.test | RUN | 2.630317 | 18.944370 | 14.184568 | 0.001786 | 0.001844 | 0.001716 |
| read_at.test | RUN | 2.551411 | 24.916250 | 18.805359 | 0.002211 | 0.002374 | 0.002044 |
| read_at_select.test | RUN | 2.566889 | 24.597394 | 18.957546 | 0.002068 | 0.002535 | 0.002027 |
| read_until.test | RUN | 1.126638 | 7.347346 | 5.163025 | 0.001365 | 0.001664 | 0.001318 |
| read_until_select.test | RUN | 1.151787 | 7.397813 | 5.334524 | 0.001486 | 0.001458 | 0.001344 |
| readable_pipe.test | LINK | 0.529969 | 3.070458 | 2.430068 | — | — | — |
| readable_pipe_select.test | LINK | 0.558744 | 3.217788 | 2.562981 | — | — | — |
| recycling_allocator.test | RUN | 0.158234 | 0.424263 | 0.473798 | 0.001268 | 0.001213 | 0.001153 |
| recycling_allocator_select.test | RUN | 0.156797 | 0.423356 | 0.472150 | 0.001208 | 0.001297 | 0.001152 |
| redirect_disposition.test | LINK | 0.716474 | 4.234209 | 3.703165 | — | — | — |
| redirect_disposition_select.test | LINK | 0.721463 | 4.230126 | 3.686498 | — | — | — |
| redirect_error.test | LINK | 0.638523 | 3.511003 | 3.211797 | — | — | — |
| redirect_error_select.test | LINK | 0.649776 | 3.506540 | 3.214393 | — | — | — |
| registered_buffer.test | LINK | 0.152022 | 0.349052 | 0.424573 | — | — | — |
| registered_buffer_select.test | LINK | 0.153205 | 0.347495 | 0.442111 | — | — | — |
| signal_set.test | RUN | 0.521027 | 2.932711 | 2.289419 | 0.001256 | 0.001394 | 0.001180 |
| signal_set_select.test | RUN | 0.545594 | 3.060221 | 2.502765 | 0.001236 | 0.001502 | 0.001141 |
| signal_set_base.test | LINK | 0.120553 | 0.263913 | 0.312530 | — | — | — |
| signal_set_base_select.test | LINK | 0.120244 | 0.269095 | 0.305850 | — | — | — |
| socket_base.test | RUN | 0.677735 | 4.294378 | 3.476604 | 0.001434 | 0.001646 | 0.001486 |
| socket_base_select.test | RUN | 0.680070 | 4.209081 | 3.437608 | 0.001349 | 0.001427 | 0.001334 |
| spawn.test | RUN | 1.152126 | 7.161322 | 5.905167 | 0.001475 | 0.001770 | 0.001502 |
| spawn_select.test | RUN | 1.157753 | 7.160257 | 5.910033 | 0.001427 | 0.001820 | 0.001579 |
| static_thread_pool.test | RUN | 0.281911 | 0.658000 | 0.776455 | 0.001191 | 0.001308 | 0.001218 |
| static_thread_pool_select.test | RUN | 0.293132 | 0.703907 | 0.979077 | 0.001188 | 0.001240 | 0.001290 |
| steady_timer.test | LINK | 0.315561 | 0.716289 | 1.050979 | — | — | — |
| steady_timer_select.test | LINK | 0.316890 | 0.745557 | 1.078689 | — | — | — |
| strand.test | RUN | 0.713308 | 4.012319 | 3.546183 | 0.002146 | 0.002030 | 0.002045 |
| strand_select.test | RUN | 0.727502 | 4.007474 | 3.469829 | 0.001929 | 0.002060 | 0.001983 |
| stream_file.test | LINK | 0.303034 | 0.625720 | 0.790044 | — | — | — |
| stream_file_select.test | LINK | 0.318440 | 0.605438 | 1.002250 | — | — | — |
| streambuf.test | RUN | 0.179152 | 0.373996 | 0.558116 | 0.000878 | 0.000985 | 0.001298 |
| streambuf_select.test | RUN | 0.172099 | 0.372885 | 0.560555 | 0.000891 | 0.000950 | 0.001335 |
| system_timer.test | LINK | 0.456324 | 2.570733 | 2.220156 | — | — | — |
| system_timer_select.test | LINK | 0.463277 | 2.531653 | 2.034227 | — | — | — |
| system_context.test | LINK | 0.189964 | 0.431625 | 0.476998 | — | — | — |
| system_context_select.test | LINK | 0.197062 | 0.464836 | 0.600880 | — | — | — |
| system_executor.test | LINK | 0.262409 | 1.446190 | 0.972401 | — | — | — |
| system_executor_select.test | LINK | 0.270190 | 1.413617 | 1.070003 | — | — | — |
| this_coro.test | LINK | 0.072607 | 0.166689 | 0.185364 | — | — | — |
| this_coro_select.test | LINK | 0.071560 | 0.161541 | 0.186286 | — | — | — |
| thread_pool.test | RUN | 0.314771 | 1.874159 | 1.253732 | 0.001559 | 0.001636 | 0.001542 |
| thread_pool_select.test | RUN | 0.320547 | 1.881321 | 1.356731 | 0.001652 | 0.001924 | 0.001620 |
| time_traits.test | LINK | 0.161243 | 0.379587 | 0.376827 | — | — | — |
| time_traits_select.test | LINK | 0.161184 | 0.507275 | 0.376821 | — | — | — |
| ts_buffer.test | LINK | 0.155046 | 0.569000 | 0.402939 | — | — | — |
| ts_buffer_select.test | LINK | 0.153134 | 0.568154 | 0.404694 | — | — | — |
| ts_executor.test | LINK | 0.224413 | 0.804197 | 0.639885 | — | — | — |
| ts_executor_select.test | LINK | 0.232106 | 0.845597 | 0.766693 | — | — | — |
| ts_internet.test | LINK | 0.245726 | 0.877607 | 0.872161 | — | — | — |
| ts_internet_select.test | LINK | 0.247487 | 0.894237 | 1.269636 | — | — | — |
| ts_io_context.test | LINK | 0.206608 | 0.669890 | 0.780854 | — | — | — |
| ts_io_context_select.test | LINK | 0.204944 | 0.714270 | 0.989635 | — | — | — |
| ts_net.test | LINK | 0.293617 | 1.048513 | 1.579186 | — | — | — |
| ts_net_select.test | LINK | 0.297171 | 1.075320 | 1.605769 | — | — | — |
| ts_netfwd.test | LINK | 0.292579 | 1.049780 | 1.572923 | — | — | — |
| ts_netfwd_select.test | LINK | 0.296073 | 1.077338 | 1.607719 | — | — | — |
| ts_socket.test | LINK | 0.237536 | 0.824436 | 1.211346 | — | — | — |
| ts_socket_select.test | LINK | 0.244239 | 0.841233 | 1.220312 | — | — | — |
| ts_timer.test | LINK | 0.211817 | 0.735438 | 1.042299 | — | — | — |
| ts_timer_select.test | LINK | 0.215607 | 0.757447 | 1.065404 | — | — | — |
| use_awaitable.test | LINK | 0.072815 | 0.247272 | 0.296302 | — | — | — |
| use_awaitable_select.test | LINK | 0.071424 | 0.242728 | 0.296567 | — | — | — |
| wait_traits.test | LINK | 0.072845 | 0.247772 | 0.298562 | — | — | — |
| wait_traits_select.test | LINK | 0.069796 | 0.246579 | 0.294709 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.072135 | 0.244804 | 0.298775 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.070860 | 0.241699 | 0.293213 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.070691 | 0.246276 | 0.294243 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.071581 | 0.248585 | 0.292979 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.073018 | 0.245818 | 0.298515 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.071105 | 0.244217 | 0.292812 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.071730 | 0.246465 | 0.294241 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.070855 | 0.246839 | 0.290873 | — | — | — |
| windows_object_handle.test | LINK | 0.200911 | 0.670673 | 0.777754 | — | — | — |
| windows_object_handle_select.test | LINK | 0.206873 | 0.709735 | 0.974219 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.207288 | 0.716600 | 0.861659 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.215670 | 0.760429 | 1.055107 | — | — | — |
| windows_random_access_handle.test | LINK | 0.199868 | 0.671194 | 0.784829 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.203506 | 0.722697 | 0.981704 | — | — | — |
| windows_stream_handle.test | LINK | 0.200893 | 0.685914 | 0.783523 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.206529 | 0.728095 | 0.986076 | — | — | — |
| writable_pipe.test | LINK | 0.374315 | 3.029514 | 2.510595 | — | — | — |
| writable_pipe_select.test | LINK | 0.405709 | 3.131298 | 2.632001 | — | — | — |
| write.test | RUN | 2.549976 | 15.781834 | 13.830991 | 0.001863 | 0.001861 | 0.001674 |
| write_select.test | RUN | 2.587961 | 15.797555 | 14.008834 | 0.001395 | 0.001894 | 0.001935 |
| write_at.test | RUN | 2.538387 | 21.161245 | 17.978356 | 0.002122 | 0.001958 | 0.002052 |
| write_at_select.test | RUN | 2.554072 | 21.070113 | 18.024534 | 0.002106 | 0.002073 | 0.001997 |
| any_executor.test | RUN | 0.838598 | 6.970613 | 5.765805 | 0.002312 | 0.001682 | 0.001551 |
| blocking.test | RUN | 1.537141 | 9.187225 | 11.578230 | 0.003444 | 0.003229 | 0.003350 |
| blocking_adaptation.test | RUN | 0.786169 | 3.930467 | 5.260527 | 0.002010 | 0.002376 | 0.002031 |
| context_as.test | RUN | 0.445812 | 2.735521 | 1.768573 | 0.001641 | 0.001568 | 0.001349 |
| executor.test | RUN | 0.113130 | 0.252340 | 0.309054 | 0.001221 | 0.001452 | 0.001312 |
| inline_exception_handling.test | RUN | 1.392218 | 8.354475 | 11.491703 | 0.002342 | 0.002314 | 0.002372 |
| invocable_archetype.test | RUN | 0.108479 | 0.245966 | 0.296177 | 0.001374 | 0.001270 | 0.001237 |
| mapping.test | RUN | 1.581043 | 8.634311 | 10.857634 | 0.002383 | 0.002457 | 0.002381 |
| outstanding_work.test | RUN | 0.709829 | 3.655048 | 4.921567 | 0.002099 | 0.002131 | 0.002119 |
| prefer_only.test | RUN | 0.243477 | 1.462135 | 1.110166 | 0.001239 | 0.001304 | 0.001246 |
| relationship.test | RUN | 0.577428 | 3.487506 | 4.994690 | 0.001453 | 0.002154 | 0.002070 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.024× | 1.028×, 1.021× | 0.997× |
| clang | 0.988× | 0.988×, 0.988× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 7 | 0.001222s | 0.001210s | 0.001238s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001205s | 0.001223s | 0.001221s | byte equality observed |
| any_completion_handler.test | 8 | 0.001022s | 0.001016s | 0.001025s | byte equality observed |
| any_completion_handler_select.test | 6 | 0.001014s | 0.001029s | 0.001010s | byte equality observed |
| any_io_executor.test | 10 | 0.001206s | 0.001199s | 0.001217s | byte equality observed |
| any_io_executor_select.test | 10 | 0.001199s | 0.001203s | 0.001205s | byte equality observed |
| append.test | 10 | 0.000981s | 0.000971s | 0.000962s | byte equality observed |
| append_select.test | 10 | 0.000971s | 0.000950s | 0.000952s | byte equality observed |
| as_tuple.test | 10 | 0.001043s | 0.001022s | 0.001040s | byte equality observed |
| as_tuple_select.test | 10 | 0.000976s | 0.000964s | 0.000954s | byte equality observed |
| bind_allocator.test | 1 | 0.001474s | 0.001507s | 0.001444s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001125s | 0.001170s | 0.001200s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000888s | 0.000879s | 0.000889s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000805s | 0.000801s | 0.000804s | byte equality observed |
| bind_executor.test | 1 | 0.001469s | 0.001434s | 0.001569s | byte equality observed |
| bind_executor_select.test | 1 | 0.001770s | 0.001643s | 0.001747s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000892s | 0.000927s | 0.000896s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000871s | 0.000896s | 0.000865s | byte equality observed |
| buffer.test | 10 | 0.000834s | 0.000861s | 0.000820s | byte equality observed |
| buffer_select.test | 10 | 0.000810s | 0.000832s | 0.000820s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001039s | 0.001028s | 0.001043s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000995s | 0.000997s | 0.000995s | byte equality observed |
| buffered_stream.test | 10 | 0.001025s | 0.001001s | 0.001021s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000985s | 0.000995s | 0.001011s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001011s | 0.001012s | 0.001025s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000998s | 0.000990s | 0.001019s | byte equality observed |
| buffers_iterator.test | 10 | 0.000815s | 0.000812s | 0.000809s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000770s | 0.000776s | 0.000795s | byte equality observed |
| cancel_after.test | 1 | 0.003069s | 0.003076s | 0.003384s | byte equality observed |
| cancel_after_select.test | 1 | 0.002620s | 0.002527s | 0.002864s | byte equality observed |
| cancel_at.test | 1 | 0.003259s | 0.003226s | 0.003586s | byte equality observed |
| cancel_at_select.test | 1 | 0.003180s | 0.003153s | 0.003433s | byte equality observed |
| co_composed.test | 10 | 0.000836s | 0.000830s | 0.000857s | byte equality observed |
| co_composed_select.test | 10 | 0.000774s | 0.000785s | 0.000796s | byte equality observed |
| compose.test | 1 | 0.001534s | 0.001435s | 0.001536s | byte equality observed |
| compose_select.test | 1 | 0.001215s | 0.001184s | 0.001238s | byte equality observed |
| composed.test | 1 | 0.001770s | 0.001827s | 0.001886s | byte equality observed |
| composed_select.test | 1 | 0.001355s | 0.001335s | 0.001416s | byte equality observed |
| config.test | 10 | 0.000915s | 0.000900s | 0.000928s | byte equality observed |
| config_select.test | 10 | 0.000880s | 0.000889s | 0.000874s | byte equality observed |
| connect_pipe.test | 10 | 0.000915s | 0.000902s | 0.000879s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000874s | 0.000856s | 0.000870s | byte equality observed |
| consign.test | 10 | 0.000888s | 0.000871s | 0.000861s | byte equality observed |
| consign_select.test | 10 | 0.000823s | 0.000839s | 0.000838s | byte equality observed |
| deadline_timer.test | 1 | 0.002278s | 0.002256s | 0.002273s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001923s | 0.001935s | 0.002002s | byte equality observed |
| deferred.test | 10 | 0.000829s | 0.000834s | 0.000830s | byte equality observed |
| deferred_select.test | 10 | 0.000754s | 0.000752s | 0.000744s | byte equality observed |
| disposition.test | 10 | 0.000781s | 0.000793s | 0.000778s | byte equality observed |
| disposition_select.test | 10 | 0.000785s | 0.000783s | 0.000789s | byte equality observed |
| error.test | 10 | 0.000758s | 0.000768s | 0.000769s | byte equality observed |
| error_select.test | 10 | 0.000775s | 0.000767s | 0.000773s | byte equality observed |
| inline_executor.test | 10 | 0.000776s | 0.000768s | 0.000768s | byte equality observed |
| inline_executor_select.test | 10 | 0.000778s | 0.000774s | 0.000770s | byte equality observed |
| inline_or_executor.test | 10 | 0.000780s | 0.000782s | 0.000777s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000783s | 0.000780s | 0.000780s | byte equality observed |
| io_context.test | 1 | 0.001772s | 0.001756s | 0.001870s | byte equality observed |
| io_context_select.test | 1 | 0.002020s | 0.002003s | 0.002180s | byte equality observed |
| io_context_strand.test | 1 | 0.002152s | 0.002024s | 0.002131s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001751s | 0.001796s | 0.001860s | byte equality observed |
| ip_host_name.test | 10 | 0.000846s | 0.000843s | 0.000843s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000759s | 0.000764s | 0.000765s | byte equality observed |
| ip_icmp.test | 10 | 0.000787s | 0.000795s | 0.000763s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000772s | 0.000794s | 0.000763s | byte equality observed |
| ip_multicast.test | 10 | 0.000853s | 0.000852s | 0.000846s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000832s | 0.000831s | 0.000825s | byte equality observed |
| ip_tcp.test | 10 | 0.001051s | 0.001046s | 0.001048s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001019s | 0.001021s | 0.001001s | byte equality observed |
| ip_udp.test | 10 | 0.000859s | 0.000863s | 0.000846s | byte equality observed |
| ip_udp_select.test | 10 | 0.000857s | 0.000852s | 0.000837s | byte equality observed |
| ip_unicast.test | 10 | 0.000822s | 0.000821s | 0.000814s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000806s | 0.000813s | 0.000806s | byte equality observed |
| ip_v6_only.test | 10 | 0.000819s | 0.000824s | 0.000814s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000808s | 0.000814s | 0.000800s | byte equality observed |
| is_read_buffered.test | 10 | 0.000762s | 0.000743s | 0.000753s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000767s | 0.000747s | 0.000743s | byte equality observed |
| is_write_buffered.test | 10 | 0.000753s | 0.000747s | 0.000749s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000758s | 0.000736s | 0.000746s | byte equality observed |
| prepend.test | 10 | 0.000810s | 0.000818s | 0.000802s | byte equality observed |
| prepend_select.test | 10 | 0.000789s | 0.000793s | 0.000778s | byte equality observed |
| read.test | 10 | 0.001112s | 0.001125s | 0.001063s | byte equality observed |
| read_at.test | 10 | 0.001340s | 0.001462s | 0.001316s | byte equality observed |
| read_at_select.test | 10 | 0.001341s | 0.001464s | 0.001309s | byte equality observed |
| read_select.test | 10 | 0.001195s | 0.001161s | 0.001077s | byte equality observed |
| read_until.test | 10 | 0.000968s | 0.000974s | 0.000888s | byte equality observed |
| read_until_select.test | 10 | 0.000973s | 0.001001s | 0.000880s | byte equality observed |
| recycling_allocator.test | 10 | 0.000841s | 0.000827s | 0.000751s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000830s | 0.000841s | 0.000789s | byte equality observed |
| signal_set.test | 10 | 0.000829s | 0.000833s | 0.000826s | byte equality observed |
| signal_set_select.test | 10 | 0.000852s | 0.000826s | 0.000847s | byte equality observed |
| socket_base.test | 10 | 0.000926s | 0.000910s | 0.000906s | byte equality observed |
| socket_base_select.test | 10 | 0.000907s | 0.000871s | 0.000901s | byte equality observed |
| spawn.test | 10 | 0.000993s | 0.000999s | 0.000961s | byte equality observed |
| spawn_select.test | 10 | 0.000966s | 0.000990s | 0.000951s | byte equality observed |
| static_thread_pool.test | 10 | 0.000826s | 0.000796s | 0.000805s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000781s | 0.000762s | 0.000752s | byte equality observed |
| strand.test | 1 | 0.001709s | 0.001687s | 0.001827s | byte equality observed |
| strand_select.test | 1 | 0.001481s | 0.001398s | 0.001448s | byte equality observed |
| streambuf.test | 10 | 0.000870s | 0.000868s | 0.000871s | byte equality observed |
| streambuf_select.test | 10 | 0.000837s | 0.000839s | 0.000837s | byte equality observed |
| thread_pool.test | 10 | 0.001552s | 0.001574s | 0.001585s | byte equality observed |
| thread_pool_select.test | 10 | 0.001553s | 0.001567s | 0.001581s | byte equality observed |
| write.test | 10 | 0.001205s | 0.001198s | 0.001177s | byte equality observed |
| write_at.test | 10 | 0.001310s | 0.001304s | 0.001324s | byte equality observed |
| write_at_select.test | 10 | 0.001310s | 0.001301s | 0.001302s | byte equality observed |
| write_select.test | 10 | 0.001201s | 0.001182s | 0.001185s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)

# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.676036 | 3.898260 | 3.587791 | 0.002444 | 0.002487 | 0.002155 |
| any_completion_executor_select.test | RUN | 0.734224 | 3.823941 | 3.705917 | 0.002786 | 0.002488 | 0.002271 |
| any_completion_handler.test | RUN | 0.738610 | 3.474318 | 3.292783 | 0.002342 | 0.002175 | 0.001694 |
| any_completion_handler_select.test | RUN | 0.765541 | 3.588972 | 3.515434 | 0.002018 | 0.001851 | 0.002088 |
| any_io_executor.test | RUN | 0.750372 | 4.066181 | 3.796739 | 0.002155 | 0.002533 | 0.002341 |
| any_io_executor_select.test | RUN | 0.749189 | 4.001884 | 3.968721 | 0.002203 | 0.002544 | 0.002025 |
| append.test | RUN | 0.634026 | 3.241809 | 2.932662 | 0.001776 | 0.002018 | 0.001929 |
| append_select.test | RUN | 0.671936 | 3.283207 | 2.917096 | 0.002148 | 0.001942 | 0.001689 |
| as_tuple.test | RUN | 0.826512 | 4.019175 | 4.018275 | 0.001900 | 0.002034 | 0.002176 |
| as_tuple_select.test | RUN | 0.820492 | 4.018332 | 4.058528 | 0.001824 | 0.002111 | 0.001781 |
| associated_allocator.test | LINK | 0.189028 | 0.333514 | 0.440405 | — | — | — |
| associated_allocator_select.test | LINK | 0.189386 | 0.339342 | 0.466833 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.195634 | 0.377109 | 0.504620 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.196330 | 0.370300 | 0.502029 | — | — | — |
| associated_executor.test | LINK | 0.276441 | 0.631881 | 0.802696 | — | — | — |
| associated_executor_select.test | LINK | 0.276860 | 0.670178 | 0.789651 | — | — | — |
| associated_immediate_executor.test | LINK | 0.261355 | 0.597698 | 0.763684 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.262838 | 0.610233 | 0.716084 | — | — | — |
| associator.test | LINK | 0.146356 | 0.296654 | 0.393371 | — | — | — |
| associator_select.test | LINK | 0.151203 | 0.303721 | 0.385845 | — | — | — |
| awaitable.test | LINK | 0.148975 | 0.279381 | 0.395409 | — | — | — |
| awaitable_select.test | LINK | 0.145158 | 0.303728 | 0.396700 | — | — | — |
| basic_datagram_socket.test | LINK | 0.430475 | 0.929659 | 1.477294 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.438308 | 0.975193 | 1.513952 | — | — | — |
| basic_deadline_timer.test | LINK | 0.518114 | 1.071289 | 1.695321 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.526516 | 1.110416 | 1.741519 | — | — | — |
| basic_file.test | LINK | 0.146284 | 0.283621 | 0.379732 | — | — | — |
| basic_file_select.test | LINK | 0.146719 | 0.290532 | 0.383841 | — | — | — |
| basic_random_access_file.test | LINK | 0.152368 | 0.293742 | 0.375332 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.148140 | 0.279750 | 0.377520 | — | — | — |
| basic_raw_socket.test | LINK | 0.435389 | 0.935856 | 1.420944 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.445919 | 0.967609 | 1.474399 | — | — | — |
| basic_readable_pipe.test | LINK | 0.419045 | 0.879273 | 1.251486 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.433367 | 0.939302 | 1.484572 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.430337 | 0.919509 | 1.471298 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.445548 | 0.956212 | 1.493020 | — | — | — |
| basic_signal_set.test | LINK | 0.414025 | 0.833918 | 1.104433 | — | — | — |
| basic_signal_set_select.test | LINK | 0.429549 | 0.900557 | 1.394425 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.437433 | 0.928180 | 1.419047 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.444589 | 0.954602 | 1.476788 | — | — | — |
| basic_stream_file.test | LINK | 0.149880 | 0.302436 | 0.397091 | — | — | — |
| basic_stream_file_select.test | LINK | 0.150094 | 0.300398 | 0.397968 | — | — | — |
| basic_stream_socket.test | LINK | 0.423135 | 0.894916 | 1.450025 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.442191 | 0.932970 | 1.444154 | — | — | — |
| basic_streambuf.test | LINK | 0.216440 | 0.437161 | 0.584043 | — | — | — |
| basic_streambuf_select.test | LINK | 0.218989 | 0.436578 | 0.575497 | — | — | — |
| basic_waitable_timer.test | LINK | 0.405219 | 0.855272 | 1.357304 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.403123 | 0.885471 | 1.392919 | — | — | — |
| basic_writable_pipe.test | LINK | 0.423583 | 0.877742 | 1.280036 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.439822 | 0.931997 | 1.508746 | — | — | — |
| bind_allocator.test | RUN | 0.673413 | 3.282011 | 3.203926 | 0.002410 | 0.002424 | 0.002104 |
| bind_allocator_select.test | RUN | 0.708002 | 3.336516 | 3.206776 | 0.002390 | 0.002030 | 0.001766 |
| bind_cancellation_slot.test | RUN | 0.679420 | 3.319604 | 3.252060 | 0.001454 | 0.001442 | 0.001510 |
| bind_cancellation_slot_select.test | RUN | 0.692459 | 3.363854 | 3.103347 | 0.001539 | 0.001511 | 0.001475 |
| bind_executor.test | RUN | 0.460957 | 2.320480 | 1.952981 | 0.002239 | 0.002313 | 0.002066 |
| bind_executor_select.test | RUN | 0.470522 | 2.377847 | 1.916610 | 0.002111 | 0.002215 | 0.001846 |
| bind_immediate_executor.test | RUN | 0.349529 | 1.971798 | 1.259983 | 0.001526 | 0.001410 | 0.001480 |
| bind_immediate_executor_select.test | RUN | 0.369301 | 1.966333 | 1.386399 | 0.001459 | 0.001364 | 0.001392 |
| buffer.test | RUN | 0.229443 | 0.791485 | 0.776936 | 0.001468 | 0.001426 | 0.001406 |
| buffer_select.test | RUN | 0.227672 | 0.794666 | 0.779452 | 0.001465 | 0.001296 | 0.001373 |
| buffer_registration.test | LINK | 0.179624 | 0.413682 | 0.487583 | — | — | — |
| buffer_registration_select.test | LINK | 0.180076 | 0.412774 | 0.480206 | — | — | — |
| buffered_read_stream.test | RUN | 0.764818 | 5.102811 | 4.798043 | 0.001868 | 0.002388 | 0.002336 |
| buffered_read_stream_select.test | RUN | 0.785886 | 5.263721 | 4.706712 | 0.001927 | 0.002416 | 0.002068 |
| buffered_stream.test | RUN | 1.223105 | 7.856360 | 7.937662 | 0.002414 | 0.002401 | 0.002334 |
| buffered_stream_select.test | RUN | 1.291998 | 7.958395 | 7.720938 | 0.002462 | 0.002326 | 0.002342 |
| buffered_write_stream.test | RUN | 1.294365 | 6.777411 | 6.803394 | 0.002242 | 0.002336 | 0.002422 |
| buffered_write_stream_select.test | RUN | 1.319102 | 6.844299 | 6.511208 | 0.002250 | 0.002602 | 0.002442 |
| buffers_iterator.test | RUN | 0.315775 | 0.662945 | 1.092845 | 0.001669 | 0.001899 | 0.001762 |
| buffers_iterator_select.test | RUN | 0.314571 | 0.655735 | 1.091080 | 0.001437 | 0.001924 | 0.001760 |
| cancel_after.test | RUN | 1.042559 | 5.354171 | 5.096360 | 0.004364 | 0.004167 | 0.004378 |
| cancel_after_select.test | RUN | 1.026590 | 5.340467 | 4.996587 | 0.004242 | 0.004115 | 0.004018 |
| cancel_at.test | RUN | 1.033218 | 4.692116 | 4.786211 | 0.004172 | 0.003762 | 0.003956 |
| cancel_at_select.test | RUN | 1.027558 | 4.625452 | 4.778563 | 0.003565 | 0.003736 | 0.003708 |
| cancellation_signal.test | LINK | 0.132123 | 0.251817 | 0.305273 | — | — | — |
| cancellation_signal_select.test | LINK | 0.176630 | 0.246745 | 0.304433 | — | — | — |
| cancellation_state.test | LINK | 0.188988 | 0.246297 | 0.333089 | — | — | — |
| cancellation_state_select.test | LINK | 0.181636 | 0.255796 | 0.417103 | — | — | — |
| cancellation_type.test | LINK | 0.143824 | 0.201407 | 0.393604 | — | — | — |
| cancellation_type_select.test | LINK | 0.141510 | 0.191525 | 0.350546 | — | — | — |
| co_composed.test | RUN | 0.143530 | 0.198792 | 0.366117 | 0.001654 | 0.001342 | 0.001697 |
| co_composed_select.test | RUN | 0.149359 | 0.197197 | 0.371263 | 0.001548 | 0.001320 | 0.001761 |
| co_spawn.test | LINK | 0.139405 | 0.196617 | 0.364345 | — | — | — |
| co_spawn_select.test | LINK | 0.138815 | 0.263227 | 0.374741 | — | — | — |
| completion_condition.test | LINK | 0.181357 | 0.367743 | 0.501077 | — | — | — |
| completion_condition_select.test | LINK | 0.180784 | 0.434045 | 0.500792 | — | — | — |
| compose.test | RUN | 0.829657 | 4.077869 | 4.125222 | 0.002521 | 0.002475 | 0.002196 |
| compose_select.test | RUN | 0.830197 | 4.053770 | 4.026130 | 0.002452 | 0.002049 | 0.002136 |
| composed.test | RUN | 0.818428 | 4.050179 | 3.991067 | 0.002138 | 0.002071 | 0.002036 |
| composed_select.test | RUN | 0.779460 | 4.027242 | 3.933227 | 0.001645 | 0.001919 | 0.001878 |
| config.test | RUN | 0.380208 | 2.613549 | 1.722929 | 0.001886 | 0.001950 | 0.001739 |
| config_select.test | RUN | 0.453752 | 2.869336 | 2.052640 | 0.001943 | 0.001874 | 0.001600 |
| connect.test | LINK | 1.448895 | 8.714404 | 8.474938 | — | — | — |
| connect_select.test | LINK | 1.427224 | 8.743556 | 8.353313 | — | — | — |
| connect_pipe.test | RUN | 0.719990 | 3.330197 | 3.097744 | 0.002133 | 0.001936 | 0.001896 |
| connect_pipe_select.test | RUN | 0.733978 | 3.460641 | 3.325785 | 0.002002 | 0.002078 | 0.001827 |
| consign.test | RUN | 0.616560 | 3.278497 | 2.821317 | 0.001879 | 0.001970 | 0.001900 |
| consign_select.test | RUN | 0.621534 | 3.326191 | 2.770619 | 0.001886 | 0.001677 | 0.001666 |
| coroutine.test | LINK | 0.155268 | 0.332179 | 0.408872 | — | — | — |
| coroutine_select.test | LINK | 0.157362 | 0.342956 | 0.433617 | — | — | — |
| deadline_timer.test | RUN | 0.902151 | 4.131416 | 4.036185 | 0.003112 | 0.003362 | 0.003736 |
| deadline_timer_select.test | RUN | 0.909182 | 4.100643 | 4.024198 | 0.003276 | 0.003393 | 0.003449 |
| deferred.test | RUN | 0.163332 | 0.297387 | 0.423172 | 0.001854 | 0.001702 | 0.001700 |
| deferred_select.test | RUN | 0.169580 | 0.299749 | 0.433431 | 0.001872 | 0.001817 | 0.001592 |
| detached.test | LINK | 0.188772 | 0.336377 | 0.476269 | — | — | — |
| detached_select.test | LINK | 0.185408 | 0.334650 | 0.480413 | — | — | — |
| disposition.test | RUN | 0.237251 | 0.786963 | 0.857430 | 0.001516 | 0.001866 | 0.001697 |
| disposition_select.test | RUN | 0.172200 | 0.771007 | 0.850524 | 0.001491 | 0.001879 | 0.001838 |
| error.test | RUN | 0.154234 | 0.748586 | 0.754834 | 0.001495 | 0.001818 | 0.001696 |
| error_select.test | RUN | 0.155090 | 0.749961 | 0.723802 | 0.001481 | 0.001914 | 0.001695 |
| file_base.test | LINK | 0.194577 | 0.628316 | 0.754135 | — | — | — |
| file_base_select.test | LINK | 0.199658 | 0.581131 | 0.553725 | — | — | — |
| fwd_first.test | LINK | 0.431630 | 0.964358 | 1.390142 | — | — | — |
| fwd_last.test | LINK | 0.436008 | 0.920422 | 1.411875 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.175149 | 0.379446 | 0.511044 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.173580 | 0.387931 | 0.506096 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.661570 | 3.314894 | 2.772669 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.653608 | 3.438454 | 2.786529 | — | — | — |
| generic_raw_protocol.test | LINK | 0.666046 | 3.401627 | 2.797731 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.652624 | 3.497919 | 2.811491 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.574865 | 2.776258 | 2.432294 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.571683 | 2.839027 | 2.413233 | — | — | — |
| generic_stream_protocol.test | LINK | 0.623406 | 2.996541 | 2.637455 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.625399 | 3.068335 | 2.686745 | — | — | — |
| high_resolution_timer.test | LINK | 0.287575 | 0.561260 | 0.809747 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.286625 | 0.588815 | 0.826559 | — | — | — |
| immediate.test | LINK | 0.194338 | 0.433194 | 0.497671 | — | — | — |
| immediate_select.test | LINK | 0.197755 | 0.447807 | 0.503943 | — | — | — |
| inline_executor.test | RUN | 0.237604 | 0.675611 | 0.750482 | 0.001450 | 0.001492 | 0.001380 |
| inline_executor_select.test | RUN | 0.239257 | 0.678062 | 0.758573 | 0.001464 | 0.001504 | 0.001388 |
| inline_or_executor.test | RUN | 0.376817 | 1.964114 | 1.410084 | 0.001524 | 0.001451 | 0.001339 |
| inline_or_executor_select.test | RUN | 0.386884 | 2.028502 | 1.551375 | 0.001485 | 0.001430 | 0.001428 |
| io_context.test | RUN | 0.538347 | 2.983332 | 2.460661 | 0.002504 | 0.002476 | 0.002452 |
| io_context_select.test | RUN | 0.551079 | 2.964731 | 2.489156 | 0.002357 | 0.002236 | 0.002155 |
| io_context_strand.test | RUN | 0.510453 | 2.528865 | 2.216987 | 0.002458 | 0.002338 | 0.002414 |
| io_context_strand_select.test | RUN | 0.515608 | 2.517180 | 2.233318 | 0.002396 | 0.002194 | 0.002149 |
| ip_address.test | LINK | 0.198514 | 0.615517 | 0.645660 | — | — | — |
| ip_address_select.test | LINK | 0.200554 | 0.610014 | 0.638365 | — | — | — |
| ip_address_v4.test | LINK | 0.199643 | 0.629027 | 0.688480 | — | — | — |
| ip_address_v4_select.test | LINK | 0.202554 | 0.626790 | 0.690065 | — | — | — |
| ip_address_v6.test | LINK | 0.237898 | 0.835769 | 0.849576 | — | — | — |
| ip_address_v6_select.test | LINK | 0.238368 | 0.837031 | 0.853402 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.176574 | 0.417882 | 0.550038 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.177157 | 0.414905 | 0.551333 | — | — | — |
| ip_basic_resolver.test | LINK | 0.276718 | 0.576995 | 0.835341 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.292367 | 0.609005 | 0.892257 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.097915 | 0.196569 | 0.338435 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.099305 | 0.197549 | 0.308884 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.179089 | 0.394986 | 0.837681 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.179339 | 0.402855 | 0.894687 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.171029 | 0.391993 | 0.868898 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.173373 | 0.386641 | 0.874185 | — | — | — |
| ip_host_name.test | RUN | 0.184803 | 0.509157 | 0.974543 | 0.001471 | 0.001416 | 0.001857 |
| ip_host_name_select.test | RUN | 0.185141 | 0.509708 | 0.965540 | 0.001482 | 0.001413 | 0.001835 |
| ip_icmp.test | RUN | 0.806570 | 6.711227 | 5.943856 | 0.001528 | 0.001977 | 0.001767 |
| ip_icmp_select.test | RUN | 0.796134 | 6.812236 | 5.822759 | 0.001500 | 0.002003 | 0.001504 |
| ip_multicast.test | RUN | 0.474631 | 3.482599 | 3.405396 | 0.001635 | 0.002140 | 0.002079 |
| ip_multicast_select.test | RUN | 0.483241 | 3.508815 | 3.357408 | 0.001629 | 0.002165 | 0.001981 |
| ip_resolver_query_base.test | LINK | 0.117391 | 0.322620 | 0.379950 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.118833 | 0.321398 | 0.380292 | — | — | — |
| ip_tcp.test | RUN | 1.195961 | 10.028510 | 9.407129 | 0.002078 | 0.002754 | 0.002952 |
| ip_tcp_select.test | RUN | 1.185747 | 10.484543 | 9.024895 | 0.002014 | 0.002785 | 0.002553 |
| ip_udp.test | RUN | 0.870073 | 7.269143 | 6.409806 | 0.001662 | 0.002143 | 0.002070 |
| ip_udp_select.test | RUN | 0.871780 | 7.308340 | 6.268042 | 0.001755 | 0.001950 | 0.002018 |
| ip_unicast.test | RUN | 0.474032 | 3.154404 | 2.959731 | 0.001678 | 0.002020 | 0.001968 |
| ip_unicast_select.test | RUN | 0.470970 | 3.190924 | 2.918973 | 0.001674 | 0.001879 | 0.001866 |
| ip_v6_only.test | RUN | 0.471506 | 3.270905 | 3.162193 | 0.001640 | 0.002056 | 0.002187 |
| ip_v6_only_select.test | RUN | 0.471265 | 3.409160 | 3.149894 | 0.001631 | 0.002112 | 0.001984 |
| is_read_buffered.test | RUN | 0.329141 | 1.043661 | 1.721807 | 0.001487 | 0.001834 | 0.001699 |
| is_read_buffered_select.test | RUN | 0.333950 | 1.058633 | 1.768425 | 0.001498 | 0.001773 | 0.001631 |
| is_write_buffered.test | RUN | 0.325621 | 1.016077 | 1.640000 | 0.001458 | 0.001759 | 0.001879 |
| is_write_buffered_select.test | RUN | 0.336681 | 1.045125 | 1.728712 | 0.001454 | 0.001881 | 0.001866 |
| local_basic_endpoint.test | LINK | 0.167992 | 0.587876 | 0.917754 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.170562 | 0.556733 | 0.908945 | — | — | — |
| local_connect_pair.test | LINK | 0.426292 | 3.229758 | 2.974959 | — | — | — |
| local_connect_pair_select.test | LINK | 0.462477 | 3.198484 | 2.923818 | — | — | — |
| local_datagram_protocol.test | LINK | 0.833728 | 4.161993 | 4.184108 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.835735 | 4.215016 | 4.131963 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.854991 | 4.150658 | 4.119410 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.860411 | 4.184094 | 4.099522 | — | — | — |
| local_stream_protocol.test | LINK | 0.801384 | 3.958783 | 3.994294 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.814061 | 3.974857 | 3.929032 | — | — | — |
| placeholders.test | LINK | 0.155785 | 0.313000 | 0.434428 | — | — | — |
| placeholders_select.test | LINK | 0.154968 | 0.303819 | 0.445409 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.416258 | 0.846898 | 1.290624 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.443753 | 0.934653 | 1.578612 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.418917 | 0.855633 | 1.260161 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.428577 | 0.916947 | 1.547179 | — | — | — |
| posix_descriptor_base.test | LINK | 0.180993 | 0.340646 | 0.441604 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.181497 | 0.325523 | 0.450579 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.816744 | 3.967671 | 3.791184 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.830201 | 4.031101 | 3.892304 | — | — | — |
| prepend.test | RUN | 0.648592 | 3.230857 | 3.013696 | 0.001696 | 0.001957 | 0.002020 |
| prepend_select.test | RUN | 0.665075 | 3.308980 | 3.018021 | 0.001686 | 0.001669 | 0.001855 |
| random_access_file.test | LINK | 0.377181 | 0.749823 | 0.990999 | — | — | — |
| random_access_file_select.test | LINK | 0.400276 | 0.835287 | 1.279804 | — | — | — |
| read.test | RUN | 2.875463 | 20.035354 | 17.420848 | 0.002858 | 0.002491 | 0.002460 |
| read_select.test | RUN | 2.871644 | 20.335227 | 17.850115 | 0.002417 | 0.002486 | 0.002258 |
| read_at.test | RUN | 2.828039 | 29.773412 | 24.493105 | 0.003549 | 0.003073 | 0.002947 |
| read_at_select.test | RUN | 2.810777 | 29.069453 | 24.333064 | 0.003040 | 0.002940 | 0.002994 |
| read_until.test | RUN | 1.326781 | 7.525128 | 6.094996 | 0.002138 | 0.002068 | 0.002186 |
| read_until_select.test | RUN | 1.327392 | 7.625825 | 6.328135 | 0.002173 | 0.002260 | 0.002076 |
| readable_pipe.test | LINK | 0.672891 | 3.279444 | 2.890077 | — | — | — |
| readable_pipe_select.test | LINK | 0.696712 | 3.456266 | 3.156361 | — | — | — |
| recycling_allocator.test | RUN | 0.204559 | 0.501917 | 0.575507 | 0.001406 | 0.001808 | 0.001894 |
| recycling_allocator_select.test | RUN | 0.212616 | 0.497894 | 0.595402 | 0.001802 | 0.001826 | 0.001861 |
| redirect_disposition.test | LINK | 0.848893 | 4.573627 | 4.496220 | — | — | — |
| redirect_disposition_select.test | LINK | 0.850398 | 4.521075 | 4.501657 | — | — | — |
| redirect_error.test | LINK | 0.765049 | 3.834569 | 3.990162 | — | — | — |
| redirect_error_select.test | LINK | 0.788564 | 3.822021 | 3.982600 | — | — | — |
| registered_buffer.test | LINK | 0.198667 | 0.414347 | 0.573799 | — | — | — |
| registered_buffer_select.test | LINK | 0.207485 | 0.388275 | 0.549789 | — | — | — |
| signal_set.test | RUN | 0.623314 | 3.156795 | 2.799023 | 0.001802 | 0.001867 | 0.001852 |
| signal_set_select.test | RUN | 0.635566 | 3.300616 | 3.047159 | 0.001890 | 0.002083 | 0.001872 |
| signal_set_base.test | LINK | 0.176013 | 0.337506 | 0.382127 | — | — | — |
| signal_set_base_select.test | LINK | 0.174129 | 0.335525 | 0.396320 | — | — | — |
| socket_base.test | RUN | 0.797013 | 4.905432 | 4.358178 | 0.002022 | 0.002145 | 0.002134 |
| socket_base_select.test | RUN | 0.802120 | 4.714891 | 4.436376 | 0.001876 | 0.002148 | 0.002044 |
| spawn.test | RUN | 1.313336 | 7.676731 | 7.238964 | 0.002092 | 0.002242 | 0.002199 |
| spawn_select.test | RUN | 1.328172 | 7.704554 | 7.226462 | 0.002177 | 0.002250 | 0.002140 |
| static_thread_pool.test | RUN | 0.373526 | 0.773109 | 1.041695 | 0.001608 | 0.001679 | 0.001873 |
| static_thread_pool_select.test | RUN | 0.400947 | 0.797606 | 1.283054 | 0.001664 | 0.001884 | 0.001795 |
| steady_timer.test | LINK | 0.402760 | 0.878908 | 1.385180 | — | — | — |
| steady_timer_select.test | LINK | 0.408135 | 0.881979 | 1.350555 | — | — | — |
| strand.test | RUN | 0.826193 | 4.267091 | 4.251451 | 0.002456 | 0.002538 | 0.002661 |
| strand_select.test | RUN | 0.863950 | 4.222472 | 4.150866 | 0.002330 | 0.002644 | 0.002812 |
| stream_file.test | LINK | 0.388431 | 0.766101 | 1.037406 | — | — | — |
| stream_file_select.test | LINK | 0.403656 | 0.811286 | 1.278185 | — | — | — |
| streambuf.test | RUN | 0.183265 | 0.538897 | 0.724844 | 0.001512 | 0.001407 | 0.001566 |
| streambuf_select.test | RUN | 0.178505 | 0.427129 | 0.609912 | 0.001448 | 0.001472 | 0.001870 |
| system_timer.test | LINK | 0.549638 | 2.759563 | 2.731791 | — | — | — |
| system_timer_select.test | LINK | 0.556949 | 2.709374 | 2.443602 | — | — | — |
| system_context.test | LINK | 0.252428 | 0.512868 | 0.615656 | — | — | — |
| system_context_select.test | LINK | 0.258238 | 0.536957 | 0.772123 | — | — | — |
| system_executor.test | LINK | 0.327541 | 1.599046 | 1.179344 | — | — | — |
| system_executor_select.test | LINK | 0.338646 | 1.559218 | 1.329850 | — | — | — |
| this_coro.test | LINK | 0.100582 | 0.196219 | 0.242688 | — | — | — |
| this_coro_select.test | LINK | 0.107914 | 0.198620 | 0.243723 | — | — | — |
| thread_pool.test | RUN | 0.384797 | 2.089865 | 1.521221 | 0.002634 | 0.002978 | 0.002757 |
| thread_pool_select.test | RUN | 0.393973 | 2.093710 | 1.691567 | 0.002685 | 0.003050 | 0.002656 |
| time_traits.test | LINK | 0.217633 | 0.576712 | 0.496384 | — | — | — |
| time_traits_select.test | LINK | 0.222372 | 0.591283 | 0.496740 | — | — | — |
| ts_buffer.test | LINK | 0.214109 | 0.650555 | 0.742373 | — | — | — |
| ts_buffer_select.test | LINK | 0.208409 | 0.640048 | 0.824435 | — | — | — |
| ts_executor.test | LINK | 0.288490 | 0.911432 | 0.929584 | — | — | — |
| ts_executor_select.test | LINK | 0.305037 | 0.962723 | 1.608103 | — | — | — |
| ts_internet.test | LINK | 0.317526 | 1.001072 | 1.615569 | — | — | — |
| ts_internet_select.test | LINK | 0.320021 | 1.019891 | 1.709779 | — | — | — |
| ts_io_context.test | LINK | 0.253706 | 0.769141 | 1.047948 | — | — | — |
| ts_io_context_select.test | LINK | 0.264039 | 0.790160 | 1.313427 | — | — | — |
| ts_net.test | LINK | 0.376286 | 1.194013 | 2.059248 | — | — | — |
| ts_net_select.test | LINK | 0.387201 | 1.210707 | 2.024366 | — | — | — |
| ts_netfwd.test | LINK | 0.380862 | 1.170383 | 2.043676 | — | — | — |
| ts_netfwd_select.test | LINK | 0.383457 | 1.236227 | 2.121076 | — | — | — |
| ts_socket.test | LINK | 0.313231 | 0.941281 | 1.577884 | — | — | — |
| ts_socket_select.test | LINK | 0.325604 | 0.975072 | 1.593072 | — | — | — |
| ts_timer.test | LINK | 0.299871 | 0.834300 | 1.402355 | — | — | — |
| ts_timer_select.test | LINK | 0.312039 | 0.805446 | 1.360742 | — | — | — |
| use_awaitable.test | LINK | 0.099117 | 0.287149 | 0.353354 | — | — | — |
| use_awaitable_select.test | LINK | 0.101392 | 0.276077 | 0.403732 | — | — | — |
| wait_traits.test | LINK | 0.101295 | 0.248571 | 0.361779 | — | — | — |
| wait_traits_select.test | LINK | 0.100801 | 0.287765 | 0.362399 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.103367 | 0.291064 | 0.404441 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.103840 | 0.286387 | 0.362500 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.105266 | 0.291337 | 0.392713 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.103908 | 0.291646 | 0.375521 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.104633 | 0.282121 | 0.372385 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.103083 | 0.290512 | 0.383425 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.140527 | 0.290073 | 0.373704 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.133244 | 0.283785 | 0.368178 | — | — | — |
| windows_object_handle.test | LINK | 0.381764 | 0.779414 | 1.003288 | — | — | — |
| windows_object_handle_select.test | LINK | 0.398616 | 0.819709 | 1.284519 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.406148 | 0.835829 | 1.119419 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.428467 | 0.872310 | 1.410205 | — | — | — |
| windows_random_access_handle.test | LINK | 0.382612 | 0.792967 | 1.012000 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.401571 | 0.856166 | 1.292988 | — | — | — |
| windows_stream_handle.test | LINK | 0.391188 | 0.763255 | 1.009500 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.400839 | 0.912092 | 1.303454 | — | — | — |
| writable_pipe.test | LINK | 0.671463 | 3.298071 | 3.080425 | — | — | — |
| writable_pipe_select.test | LINK | 0.691364 | 3.358334 | 3.206887 | — | — | — |
| write.test | RUN | 2.796452 | 16.490173 | 17.448907 | 0.002780 | 0.002511 | 0.002564 |
| write_select.test | RUN | 2.844253 | 16.618368 | 17.504366 | 0.002770 | 0.002502 | 0.002532 |
| write_at.test | RUN | 2.769083 | 23.276913 | 22.435636 | 0.002950 | 0.002692 | 0.002745 |
| write_at_select.test | RUN | 2.783282 | 23.351669 | 22.447918 | 0.002959 | 0.002547 | 0.003097 |
| any_executor.test | RUN | 0.968346 | 7.715047 | 6.608728 | 0.002762 | 0.002612 | 0.002742 |
| blocking.test | RUN | 1.985471 | 9.518033 | 13.946811 | 0.007546 | 0.007532 | 0.007467 |
| blocking_adaptation.test | RUN | 1.016682 | 4.210145 | 6.471712 | 0.003918 | 0.004286 | 0.004312 |
| context_as.test | RUN | 0.533026 | 2.877242 | 2.178599 | 0.001614 | 0.001976 | 0.002055 |
| executor.test | RUN | 0.155461 | 0.297568 | 0.410239 | 0.001904 | 0.001832 | 0.001809 |
| inline_exception_handling.test | RUN | 1.871254 | 9.132930 | 13.055598 | 0.005255 | 0.005112 | 0.005566 |
| invocable_archetype.test | RUN | 0.156014 | 0.293128 | 0.411762 | 0.001874 | 0.001782 | 0.001665 |
| mapping.test | RUN | 1.919146 | 8.721220 | 13.683625 | 0.005442 | 0.005391 | 0.005481 |
| outstanding_work.test | RUN | 0.962729 | 3.805421 | 6.071004 | 0.004258 | 0.003787 | 0.004062 |
| prefer_only.test | RUN | 0.320375 | 1.538265 | 1.420562 | 0.001928 | 0.001945 | 0.001717 |
| relationship.test | RUN | 0.819988 | 3.814822 | 5.911461 | 0.002926 | 0.004120 | 0.003042 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 1.007×, 0.963× | 0.993× |
| clang | 0.998× | 1.010×, 0.985× | 1.043× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 4 | 0.001640s | 0.001616s | 0.001701s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001652s | 0.001608s | 0.001591s | byte equality observed |
| any_completion_handler.test | 9 | 0.001289s | 0.001289s | 0.001264s | byte equality observed |
| any_completion_handler_select.test | 5 | 0.001306s | 0.001269s | 0.001294s | byte equality observed |
| any_io_executor.test | 3 | 0.001635s | 0.001578s | 0.001580s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001625s | 0.001583s | 0.001634s | byte equality observed |
| append.test | 10 | 0.001203s | 0.001185s | 0.001230s | byte equality observed |
| append_select.test | 10 | 0.001187s | 0.001176s | 0.001175s | byte equality observed |
| as_tuple.test | 9 | 0.001272s | 0.001256s | 0.001238s | byte equality observed |
| as_tuple_select.test | 9 | 0.001232s | 0.001194s | 0.001189s | byte equality observed |
| bind_allocator.test | 1 | 0.001680s | 0.001671s | 0.001641s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001467s | 0.001439s | 0.001442s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001236s | 0.001174s | 0.001205s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001095s | 0.001064s | 0.001122s | byte equality observed |
| bind_executor.test | 1 | 0.001726s | 0.001753s | 0.001711s | byte equality observed |
| bind_executor_select.test | 1 | 0.002066s | 0.002028s | 0.002015s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001086s | 0.001071s | 0.001123s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001069s | 0.001025s | 0.001057s | byte equality observed |
| buffer.test | 10 | 0.001047s | 0.001042s | 0.001021s | byte equality observed |
| buffer_select.test | 10 | 0.001064s | 0.001043s | 0.001024s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001373s | 0.001360s | 0.001374s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001313s | 0.001304s | 0.001332s | byte equality observed |
| buffered_stream.test | 10 | 0.001332s | 0.001307s | 0.001316s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001307s | 0.001270s | 0.001278s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001336s | 0.001337s | 0.001292s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001301s | 0.001309s | 0.001291s | byte equality observed |
| buffers_iterator.test | 10 | 0.001011s | 0.000999s | 0.001020s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000989s | 0.001015s | 0.000974s | byte equality observed |
| cancel_after.test | 1 | 0.003632s | 0.003683s | 0.003790s | byte equality observed |
| cancel_after_select.test | 1 | 0.003011s | 0.002988s | 0.003123s | byte equality observed |
| cancel_at.test | 1 | 0.003986s | 0.003931s | 0.003965s | byte equality observed |
| cancel_at_select.test | 1 | 0.003825s | 0.003625s | 0.003819s | byte equality observed |
| co_composed.test | 10 | 0.001096s | 0.001040s | 0.001046s | byte equality observed |
| co_composed_select.test | 10 | 0.001010s | 0.000996s | 0.001010s | byte equality observed |
| compose.test | 1 | 0.001753s | 0.001769s | 0.001746s | byte equality observed |
| compose_select.test | 1 | 0.001458s | 0.001420s | 0.001419s | byte equality observed |
| composed.test | 1 | 0.002118s | 0.002077s | 0.002083s | byte equality observed |
| composed_select.test | 1 | 0.001566s | 0.001557s | 0.001592s | byte equality observed |
| config.test | 10 | 0.001113s | 0.001082s | 0.001085s | byte equality observed |
| config_select.test | 10 | 0.001100s | 0.001062s | 0.001087s | byte equality observed |
| connect_pipe.test | 10 | 0.001088s | 0.001051s | 0.001073s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001085s | 0.001078s | 0.001079s | byte equality observed |
| consign.test | 10 | 0.001100s | 0.001075s | 0.001063s | byte equality observed |
| consign_select.test | 10 | 0.001075s | 0.001022s | 0.001057s | byte equality observed |
| deadline_timer.test | 1 | 0.002494s | 0.002674s | 0.002563s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002319s | 0.002366s | 0.002381s | byte equality observed |
| deferred.test | 10 | 0.001017s | 0.000992s | 0.001035s | byte equality observed |
| deferred_select.test | 10 | 0.000945s | 0.000951s | 0.000981s | byte equality observed |
| disposition.test | 10 | 0.001001s | 0.000995s | 0.001025s | byte equality observed |
| disposition_select.test | 10 | 0.001005s | 0.001029s | 0.001021s | byte equality observed |
| error.test | 10 | 0.001011s | 0.000997s | 0.000961s | byte equality observed |
| error_select.test | 10 | 0.000988s | 0.001023s | 0.000996s | byte equality observed |
| inline_executor.test | 10 | 0.000995s | 0.001000s | 0.001034s | byte equality observed |
| inline_executor_select.test | 10 | 0.000985s | 0.000993s | 0.000997s | byte equality observed |
| inline_or_executor.test | 10 | 0.001021s | 0.001015s | 0.001005s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001003s | 0.001007s | 0.001008s | byte equality observed |
| io_context.test | 1 | 0.001960s | 0.002012s | 0.001952s | byte equality observed |
| io_context_select.test | 1 | 0.002232s | 0.002273s | 0.002007s | byte equality observed |
| io_context_strand.test | 1 | 0.002338s | 0.002354s | 0.002352s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002090s | 0.002041s | 0.002031s | byte equality observed |
| ip_host_name.test | 7 | 0.001061s | 0.001038s | 0.001041s | byte equality observed |
| ip_host_name_select.test | 7 | 0.001011s | 0.000957s | 0.000997s | byte equality observed |
| ip_icmp.test | 10 | 0.001020s | 0.000999s | 0.001037s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001034s | 0.000987s | 0.001028s | byte equality observed |
| ip_multicast.test | 9 | 0.001125s | 0.001089s | 0.001092s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001124s | 0.001094s | 0.001056s | byte equality observed |
| ip_tcp.test | 9 | 0.001583s | 0.001527s | 0.001499s | byte equality observed |
| ip_tcp_select.test | 9 | 0.001446s | 0.001499s | 0.001487s | byte equality observed |
| ip_udp.test | 10 | 0.001164s | 0.001203s | 0.001141s | byte equality observed |
| ip_udp_select.test | 10 | 0.001134s | 0.001151s | 0.001095s | byte equality observed |
| ip_unicast.test | 10 | 0.001132s | 0.001120s | 0.001066s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001101s | 0.001106s | 0.001070s | byte equality observed |
| ip_v6_only.test | 10 | 0.001102s | 0.001091s | 0.001087s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001115s | 0.001069s | 0.001072s | byte equality observed |
| is_read_buffered.test | 10 | 0.001006s | 0.001022s | 0.000984s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001001s | 0.001014s | 0.001009s | byte equality observed |
| is_write_buffered.test | 10 | 0.001027s | 0.001007s | 0.001031s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001025s | 0.001035s | 0.001019s | byte equality observed |
| prepend.test | 10 | 0.001114s | 0.001093s | 0.001124s | byte equality observed |
| prepend_select.test | 10 | 0.001066s | 0.001059s | 0.001073s | byte equality observed |
| read.test | 10 | 0.001497s | 0.001462s | 0.001444s | byte equality observed |
| read_at.test | 10 | 0.001780s | 0.001846s | 0.001753s | byte equality observed |
| read_at_select.test | 10 | 0.001780s | 0.001908s | 0.001714s | byte equality observed |
| read_select.test | 10 | 0.001465s | 0.001426s | 0.001448s | byte equality observed |
| read_until.test | 10 | 0.001225s | 0.001165s | 0.001208s | byte equality observed |
| read_until_select.test | 10 | 0.001248s | 0.001190s | 0.001199s | byte equality observed |
| recycling_allocator.test | 10 | 0.001010s | 0.001037s | 0.001042s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001009s | 0.001002s | 0.001049s | byte equality observed |
| signal_set.test | 10 | 0.001070s | 0.001039s | 0.001018s | byte equality observed |
| signal_set_select.test | 10 | 0.001045s | 0.001090s | 0.000996s | byte equality observed |
| socket_base.test | 10 | 0.001164s | 0.001156s | 0.001189s | byte equality observed |
| socket_base_select.test | 10 | 0.001145s | 0.001131s | 0.001144s | byte equality observed |
| spawn.test | 10 | 0.001242s | 0.001261s | 0.001232s | byte equality observed |
| spawn_select.test | 10 | 0.001240s | 0.001226s | 0.001240s | byte equality observed |
| static_thread_pool.test | 10 | 0.001009s | 0.001008s | 0.001057s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001011s | 0.000969s | 0.000993s | byte equality observed |
| strand.test | 1 | 0.002021s | 0.002137s | 0.002074s | byte equality observed |
| strand_select.test | 1 | 0.001671s | 0.001659s | 0.001720s | byte equality observed |
| streambuf.test | 10 | 0.001065s | 0.001068s | 0.001040s | byte equality observed |
| streambuf_select.test | 10 | 0.001041s | 0.001047s | 0.001024s | byte equality observed |
| thread_pool.test | 10 | 0.002203s | 0.002194s | 0.002219s | byte equality observed |
| thread_pool_select.test | 10 | 0.002216s | 0.002248s | 0.002223s | byte equality observed |
| write.test | 10 | 0.001539s | 0.001537s | 0.001521s | byte equality observed |
| write_at.test | 10 | 0.001698s | 0.001660s | 0.001649s | byte equality observed |
| write_at_select.test | 10 | 0.001625s | 0.001650s | 0.001658s | byte equality observed |
| write_select.test | 10 | 0.001565s | 0.001501s | 0.001618s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
